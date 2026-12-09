#[allow(dead_code)]
mod support;

use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::Screen;
use app::bankruptcy::Ports;
use app::main_screen::{tick, GameState, TickEnd};
use app::month_end::MonthEnd;
use app::ports::*;
use domain::calendar::Date;
use domain::real48::Real48;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::io::Write;
use std::rc::Rc;
use support::play::play;
use support::run::Run;

#[derive(Clone)]
struct Clockwork(Rc<Cell<u32>>);
impl Clock for Clockwork {
    fn now(&self) -> Timestamp {
        let ms = self.0.get();
        Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: (ms / 1000) as u8, hundredths: (ms % 1000 / 10) as u8 }
    }
    fn sleep(&mut self, ms: u32) {
        self.0.set(self.0.get() + ms);
    }
}

struct Idle {
    script: VecDeque<Key>,
    clock: Clockwork,
    canvas: Rc<RefCell<Canvas>>,
    line: CrtLine,
}
impl PlayerInput for Idle {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        if wait_ms == NO_LIMIT {
            self.canvas.borrow_mut().close_box();
            return Some(self.script.pop_front().unwrap_or(Key::Esc));
        }
        assert!(self.clock.0.get() < 60_000, "the tick did not end");
        self.clock.sleep(wait_ms);
        None
    }
    fn read_line(&mut self, _: usize) -> String {
        String::new()
    }
    fn flush(&mut self) {}
    fn key_pressed(&mut self) -> bool {
        false
    }
    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.line
    }
}

struct Drawn {
    canvas: Rc<RefCell<Canvas>>,
    m: adapter_messages::MessagesUk,
    views: Vec<View>,
    saved: Vec<Screen>,
}
impl Presenter for Drawn {
    fn show(&mut self, view: View) {
        let mut c = self.canvas.borrow_mut();
        if view == View::SaveScreen {
            self.saved.push(c.screen.clone());
        }
        c.show(&view, &self.m).unwrap();
        self.views.push(view);
    }
}

struct Silent;
impl Speaker for Silent {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
    fn beep(&mut self) {}
    fn set_on(&mut self, _: bool) {}
}

fn game() -> (GameState, u32) {
    let run = Run::load("visits-two-78563412").unwrap();
    let mut g = play(run.seed, run.keys[..9].to_vec(), |input| input).state.unwrap();
    g.calendar.date = Date { day_of_month: 10, month: 1, year: 2000 };
    g.calendar.last_tick_second = 0;
    (g, run.seed)
}

fn cells(s: &Screen) -> Vec<adapter_terminal::screen::Cell> {
    (1..=25).flat_map(|row| (1..=80).map(move |col| s.cell(col, row))).collect()
}

fn rows(s: &Screen) -> String {
    (1..=25).map(|r| format!("{r:2}|{}", s.row_text(r))).collect::<Vec<_>>().join("\n")
}

struct Rig {
    canvas: Rc<RefCell<Canvas>>,
    drawn: Drawn,
    input: Idle,
    clock: Clockwork,
    random: adapter_random::OriginalRandom,
}
impl Rig {
    fn new(seed: u32) -> Self {
        let m = adapter_messages::MessagesUk::new().unwrap();
        let mut canvas = Canvas::default();
        canvas.show(&View::MainScreen, &m).unwrap();
        let canvas = Rc::new(RefCell::new(canvas));
        let clock = Clockwork(Rc::new(Cell::new(100)));
        let drawn = Drawn { canvas: canvas.clone(), m, views: vec![], saved: vec![] };
        let input = Idle { script: VecDeque::new(), clock: clock.clone(), canvas: canvas.clone(), line: CrtLine::default() };
        Rig { canvas, drawn, input, clock, random: adapter_random::OriginalRandom::new(seed) }
    }
    fn screen(&self) -> Screen {
        self.canvas.borrow().screen.clone()
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_bankruptcy_at_the_days_end_leaves_no_act_on_the_screen() {
    for (money, turn_after) in [(-1, 2), (-1_000_000_000, 1)] {
        let (mut g, seed) = game();
        let i = usize::from(g.turns.current) - 1;
        g.start.players[i].money = Real48::from_i32(money);
        g.calendar.hospital_days_left[i] = 2;
        let mut rig = Rig::new(seed);
        let scores = support::play::original_scores();
        let mut month_end = MonthEnd::new(&scores);
        let (mut clk, mut speaker, mut log) = (rig.clock.clone(), Silent, NoLog);
        let mut p = Ports { presenter: &mut rig.drawn, input: &mut rig.input, clock: &mut clk, random: &mut rig.random, speaker: &mut speaker, log: &mut log };
        let end = tick(&mut g, &mut p, &mut month_end).unwrap();
        assert_eq!((end, g.turns.current), (TickEnd::Key(Key::Esc), turn_after), "money {money}");
        let after = rig.screen();
        assert!(!after.row_text(13).contains("Акт на продаж майна"), "money {money}: the act is left\n{}", rows(&after));
        assert_eq!(rig.drawn.saved.len(), 1, "money {money}: the bankruptcy's save only");
        assert!(cells(&after) == cells(&rig.drawn.saved[0]), "money {money}: not the saved screen\n{}", rows(&after));
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn after_a_restaurant_bankruptcy_the_days_restore_brings_back_the_restaurant() {
    let (mut g, seed) = game();
    let i = usize::from(g.turns.current) - 1;
    g.start.players[i].money = Real48::ZERO;
    g.music = support::shipped_music();
    assert!(g.music.is_some(), "the shipped music, for the «Color Music» window");
    let mut rig = Rig::new(seed);
    let main = rig.screen();
    let (mut clk, mut speaker, mut log) = (rig.clock.clone(), Silent, NoLog);
    let mut p = Ports { presenter: &mut rig.drawn, input: &mut rig.input, clock: &mut clk, random: &mut rig.random, speaker: &mut speaker, log: &mut log };
    p.presenter.show(View::SaveScreen);
    assert_eq!(app::restaurant::restaurant_visit(&mut g, &mut p).unwrap(), std::ops::ControlFlow::Continue(()), "two players: the game goes on");
    p.presenter.show(View::RestoreScreen);
    let v = &rig.drawn.views;
    let music = v.iter().position(|x| *x == View::ColorMusic).expect("the «Color Music» window");
    let sale_save = v.iter().rposition(|x| *x == View::SaveScreen).unwrap();
    assert!(music < sale_save, "{v:?}");
    let restores = |x: &&View| matches!(x, View::RestoreScreen | View::RestoreScreenCells | View::HighScoresClose | View::MainScreenRestore);
    assert_eq!(v[music..sale_save].iter().filter(restores).count(), 0, "the restaurant restores nothing itself: {v:?}");
    let after = rig.screen();
    assert!(cells(&after) == cells(&rig.drawn.saved[1]), "the day's restore puts back the sale's save\n{}", rows(&after));
    assert!(cells(&after) != cells(&main), "and that is not the main screen\n{}", rows(&after));
}

#[derive(Clone, Default)]
struct Frames(Rc<RefCell<(String, Vec<String>)>>);
impl Write for Frames {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().0.push_str(std::str::from_utf8(buf).expect("render writes UTF-8"));
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        let mut f = self.0.borrow_mut();
        let raw = std::mem::take(&mut f.0);
        let mut text = String::new();
        let mut chars = raw.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                chars.by_ref().find(|c| c.is_ascii_alphabetic());
            } else {
                text.push(c);
            }
        }
        f.1.push(text);
        Ok(())
    }
}
impl Frames {
    fn last(&self) -> String {
        self.0.borrow().1.last().cloned().expect("a frame")
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_market_bankruptcy_returns_to_the_main_screen() {
    for (random_seed, leaves) in [(None, false), (Some(30), true)] {
        let (mut g, seed) = game();
        let i = usize::from(g.turns.current) - 1;
        if leaves {
            let b = &mut g.start.players[i];
            (b.oil, b.land, b.house_rooms) = (Real48::ZERO, Real48::ZERO, 0);
            g.start.market.house_value = Real48::ZERO;
        }
        let m = &g.start.market;
        g.start.players[i].money = m.car_price[0].add(Real48::from_i32(1)).unwrap().sub(m.car_value).unwrap();
        let frames = Frames::default();
        let terminal = adapter_terminal::Terminal::new(Box::new(adapter_messages::MessagesUk::new().unwrap()), Box::new(frames.clone()));
        let mut presenter = terminal.presenter();
        presenter.show(View::MainScreen);
        let main = frames.last();
        terminal.save_main();
        let clock = Clockwork(Rc::new(Cell::new(100)));
        let unused = Rc::new(RefCell::new(Canvas::default()));
        let mut input = Idle { script: VecDeque::from([Key::Enter, Key::Char('1')]), clock: clock.clone(), canvas: unused, line: CrtLine::default() };
        let mut random = adapter_random::OriginalRandom::new(random_seed.unwrap_or(seed));
        let (mut clk, mut speaker, mut log) = (clock, Silent, NoLog);
        let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clk, random: &mut random, speaker: &mut speaker, log: &mut log };
        assert_eq!(app::market::market_visit(&mut g, &mut p).unwrap(), std::ops::ControlFlow::Continue(()), "two players: the game goes on");
        assert_eq!((g.turns.current, g.turns.out[i]), if leaves { (1, true) } else { (2, false) }, "b leaves: {leaves}");
        assert!(frames.0.borrow().1.iter().any(|f| f.contains("Ринок")), "the market was drawn");
        assert!(frames.0.borrow().1.iter().any(|f| f.contains("Банкрут!")), "leaves {leaves}: the bailiff ran (0000:318D)");
        assert!(frames.last().contains("Ринок"), "leaves {leaves}: the visit ends on the sale's restore of the market");
        terminal.restore_main();
        assert!(frames.last() == main, "leaves {leaves}: the main screen comes back\n{}", frames.last());
    }
}
