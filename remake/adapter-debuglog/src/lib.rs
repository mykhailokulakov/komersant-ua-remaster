pub mod replay;

use app::ports::{CheckEnd, Clock, CrtLine, GameEnd, GameLog, Key, Note, PlayerInput, Presenter, RandomSource, Timestamp, View};
use domain::calendar::Date;
use domain::real48::Real48;
use domain::real48_text::str_real;
use domain::rolls::Rolls;
use replay::Script;
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

pub const FORMAT: &str = "# komersant debug log 1";

pub type Shared = Rc<RefCell<Log>>;

pub struct Log {
    sink: Sink,
    stamp: Box<dyn Fn() -> Timestamp>,
    date: Option<Date>,
    player: u8,
    clock: Option<Timestamp>,
    place: &'static str,
    quiet: bool,
    balances: [Option<[Real48; 4]>; 6],
    pub error: Option<String>,
}

enum Sink {
    Out(Box<dyn Write>),
    Replay(Script),
}

impl Log {
    pub fn create(out: Box<dyn Write>, stamp: Box<dyn Fn() -> Timestamp>, build: &str, music: Option<(&str, &str)>) -> Shared {
        let start = stamp();
        let music = music.map_or("none".to_string(), |(path, sha)| format!("{path:?} sha256 {sha}"));
        let header = format!(
            "{FORMAT}\n# build {build}\n# started {}\n# music {music}\n",
            format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", start.year, start.month, start.day, start.hour, start.minute, start.second)
        );
        let mut log = Log::over(Sink::Out(out), stamp);
        log.put(header.as_bytes());
        Rc::new(RefCell::new(log))
    }

    fn over(sink: Sink, stamp: Box<dyn Fn() -> Timestamp>) -> Log {
        Log { sink, stamp, date: None, player: 0, clock: None, place: "other", quiet: true, balances: [None; 6], error: None }
    }

    fn put(&mut self, bytes: &[u8]) {
        if let (Sink::Out(out), None) = (&mut self.sink, &self.error) {
            if let Err(e) = out.write_all(bytes).and_then(|()| out.flush()) {
                self.error = Some(e.to_string());
            }
        }
    }

    fn line(&mut self, kind: &str) {
        let date = self.date.map_or("--.--.----".to_string(), |d| format!("{:02}.{:02}.{:04}", d.day_of_month, d.month, d.year));
        let body = format!("{date} p{} {kind}", self.player);
        self.quiet = false;
        if let Sink::Replay(script) = &mut self.sink {
            return script.expect(&body);
        }
        let t = (self.stamp)();
        let line = format!("{:02}:{:02}:{:02}.{:02} {body}\n", t.hour, t.minute, t.second, t.hundredths);
        self.put(line.as_bytes());
    }

    pub fn comment(&mut self, text: &str) {
        let one: String = text.trim().chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        self.put(format!("# {one}\n").as_bytes());
    }

    pub fn seed(&mut self, seed: u32) {
        self.line(&format!("seed {seed:08X}"));
    }

    fn key(&mut self, key: Key) {
        let kind = format!("key {} {key:?}", self.place);
        self.line(&kind);
    }

    fn reading(&mut self, t: Timestamp) {
        let second = |t: Timestamp| (t.year, t.month, t.day, t.second_of_day());
        if self.clock.map(second) != Some(second(t)) {
            self.line(&clock_fields(t));
        }
        self.clock = Some(t);
    }

    fn view(&mut self, view: &View) {
        self.place = match view {
            View::MessageBox { title, text } => {
                let ids = |l: &app::ports::Line| l.ids().map(|id| id.0).collect::<Vec<_>>().join(" ");
                let kind = format!("box {} / {}", ids(title), ids(text));
                self.line(&kind);
                "box"
            }
            View::MainScreen | View::MainScreenRestore | View::Panel(_) | View::RestoreScreen => "main",
            _ => "other",
        };
    }

    fn note(&mut self, note: Note) {
        match note {
            Note::Day { player, date } => {
                (self.player, self.date) = (player, Some(date));
                self.line("day");
            }
            Note::Check { label, end } => {
                if !self.quiet || end != CheckEnd::Fell {
                    let end = match end {
                        CheckEnd::Fell => "fell",
                        CheckEnd::Ended => "ended",
                        CheckEnd::GameOver => "over",
                    };
                    self.line(&format!("check {label} {end}"));
                }
            }
            Note::Balances { player, money, debt, deposit, oil } => {
                let now = [money, debt, deposit, oil];
                self.player = player;
                let last = &mut self.balances[usize::from(player).min(5)];
                if *last != Some(now) {
                    *last = Some(now);
                    let [m, d, l, o] = now.map(|x| amount(x, 2));
                    self.line(&format!("money {m} debt {d} deposit {l} oil {o}"));
                }
            }
            Note::MonthEnd => self.line("month-end"),
            Note::YearEnd => self.line("year-end"),
            Note::GameEnd(GameEnd::Quit) => self.line("end quit"),
            Note::GameEnd(GameEnd::Over) => self.line("end over"),
        }
        self.quiet = true;
    }
}

fn clock_fields(t: Timestamp) -> String {
    format!("clock {:02}:{:02}:{:02}.{:02} {:04}-{:02}-{:02}", t.hour, t.minute, t.second, t.hundredths, t.year, t.month, t.day)
}

fn amount(x: Real48, decimals: i16) -> String {
    str_real(x, 0, decimals, 255).unwrap_or_else(|_| format!("{:02x?}", x.to_bytes()))
}

pub struct Notes(pub Shared);
impl GameLog for Notes {
    fn note(&mut self, note: Note) {
        self.0.borrow_mut().note(note);
    }
}

pub struct LoggedInput<I> {
    pub inner: I,
    pub log: Shared,
}
impl<I: PlayerInput> PlayerInput for LoggedInput<I> {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        let key = self.inner.next_key(wait_ms);
        if let Some(k) = key {
            self.log.borrow_mut().key(k);
        }
        key
    }
    fn read_line(&mut self, max: usize) -> String {
        let text = self.inner.read_line(max);
        self.log.borrow_mut().line(&format!("line {text:?}"));
        text
    }
    fn flush(&mut self) {
        self.inner.flush();
    }
    fn key_pressed(&mut self) -> bool {
        let yes = self.inner.key_pressed();
        if yes {
            self.log.borrow_mut().line("pressed");
        }
        yes
    }
    fn input_line(&mut self) -> &mut CrtLine {
        self.inner.input_line()
    }
}

pub struct LoggedClock<C> {
    pub inner: C,
    pub log: Shared,
}
impl<C: Clock> Clock for LoggedClock<C> {
    fn now(&self) -> Timestamp {
        let t = self.inner.now();
        self.log.borrow_mut().reading(t);
        t
    }
    fn sleep(&mut self, ms: u32) {
        self.inner.sleep(ms);
    }
}

pub struct LoggedRandom<R> {
    pub inner: R,
    pub log: Shared,
}
impl<R: RandomSource> Rolls for LoggedRandom<R> {
    fn random(&mut self, n: u16) -> u16 {
        let v = self.inner.random(n);
        self.log.borrow_mut().line(&format!("draw random({n}) {v}"));
        v
    }
    fn random_real(&mut self) -> Real48 {
        let u = self.inner.random_real();
        self.log.borrow_mut().line(&format!("draw real {}", amount(u, 10)));
        u
    }
}
impl<R: RandomSource> RandomSource for LoggedRandom<R> {}

pub struct LoggedPresenter<P> {
    pub inner: P,
    pub log: Shared,
}
impl<P: Presenter> Presenter for LoggedPresenter<P> {
    fn show(&mut self, view: View) {
        self.log.borrow_mut().view(&view);
        self.inner.show(view);
    }
}
