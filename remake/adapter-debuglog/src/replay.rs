use crate::{Log, Shared, FORMAT};
use app::ports::{Clock, CrtLine, Key, PlayerInput, Timestamp, NO_LIMIT};
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

const IDLE_LIMIT: u32 = 200_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    Matched { lines: usize },
    Diverged { line: usize, log: String, replay: String },
}

impl std::fmt::Display for Stop {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Stop::Matched { lines } => write!(f, "replay matched {lines} lines"),
            Stop::Diverged { line, log, replay } => write!(f, "replay diverged at line {line}: log {log:?}, replay {replay:?}"),
        }
    }
}

fn stop(s: Stop) -> ! {
    std::panic::resume_unwind(Box::new(s))
}

pub struct Script {
    lines: Vec<(usize, String)>,
    at: usize,
    idle: u32,
    pub music: Option<(String, String)>,
    pub seed: Option<u32>,
}

impl Script {
    pub fn parse(text: &str) -> Result<Script, String> {
        let mut rows = text.lines().enumerate().map(|(n, l)| (n + 1, l));
        if rows.next().map(|(_, l)| l) != Some(FORMAT) {
            return Err(format!("not a debug log: the first line is not {FORMAT:?}"));
        }
        let mut music = None;
        let mut lines = vec![];
        for (n, row) in rows {
            if let Some(header) = row.strip_prefix("# ") {
                if let Some(m) = header.strip_prefix("music ").filter(|m| *m != "none") {
                    let (path, sha) = m.rsplit_once(" sha256 ").ok_or(format!("line {n}: a music line without its sha256"))?;
                    music = Some((unquote(path).ok_or(format!("line {n}: a music path that is not a quoted string"))?, sha.to_string()));
                }
                continue;
            }
            let body = row.split_once(' ').map(|(_, b)| b).filter(|b| fields(b).is_some());
            let body = body.ok_or(format!("line {n}: not a log line (time, date, player, kind): {row:?}"))?;
            lines.push((n, body.to_string()));
        }
        let seed = lines.iter().find_map(|(_, l)| fields(l).filter(|f| f.1 == "seed").map(|f| f.2.to_string()));
        let seed = seed.map(|s| u32::from_str_radix(&s, 16).map_err(|_| format!("seed {s:?} is not hex"))).transpose()?;
        Ok(Script { lines, at: 0, idle: 0, music, seed })
    }

    fn next(&self) -> Option<(usize, &str, &str)> {
        let (n, l) = self.lines.get(self.at)?;
        let (_, kind, rest) = fields(l)?;
        Some((*n, kind, rest))
    }

    fn here(&self) -> (usize, String) {
        self.lines.get(self.at).cloned().unwrap_or((self.lines.last().map_or(1, |l| l.0 + 1), "<end of log>".to_string()))
    }

    fn diverge(&self, replay: String) -> ! {
        let (line, log) = self.here();
        stop(Stop::Diverged { line, log, replay })
    }

    pub(crate) fn expect(&mut self, body: &str) {
        match self.lines.get(self.at) {
            Some((_, l)) if l == body => {
                self.at += 1;
                self.idle = 0;
            }
            _ => self.diverge(body.to_string()),
        }
    }

    fn end(&self) -> ! {
        stop(Stop::Matched { lines: self.lines.len() })
    }

    fn idle(&mut self, what: &str) {
        self.idle += 1;
        if self.idle > IDLE_LIMIT {
            self.diverge(format!("<{what} {IDLE_LIMIT} times with no line written>"));
        }
    }
}

fn fields(body: &str) -> Option<(&str, &str, &str)> {
    let mut f = body.splitn(4, ' ');
    let (_date, player, kind) = (f.next()?, f.next()?, f.next()?);
    Some((player, kind, f.next().unwrap_or("")))
}

pub fn log_over(script: Script) -> Shared {
    let zero = Timestamp { year: 0, month: 0, day: 0, hour: 0, minute: 0, second: 0, hundredths: 0 };
    Rc::new(RefCell::new(Log::over(crate::Sink::Replay(script), Box::new(move || zero))))
}

fn with<T>(log: &Shared, f: impl FnOnce(&mut Script) -> T) -> T {
    match &mut log.borrow_mut().sink {
        crate::Sink::Replay(s) => f(s),
        crate::Sink::Out(_) => panic!("replay ports need a log built by `log_over`"),
    }
}

pub struct ReplayInput {
    pub log: Shared,
    line: CrtLine,
}
impl ReplayInput {
    pub fn new(log: Shared) -> Self {
        ReplayInput { log, line: CrtLine::default() }
    }
}
impl PlayerInput for ReplayInput {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        with(&self.log, |s| match s.next() {
            None => s.end(),
            Some((_, "key", rest)) => match rest.split_once(' ').and_then(|(_, k)| parse_key(k)) {
                Some(k) => Some(k),
                None => s.diverge("<a key line the replay cannot read>".into()),
            },
            Some(_) if wait_ms == NO_LIMIT => s.diverge("<the game waits for a key>".into()),
            Some(_) => {
                s.idle("a timed key read");
                None
            }
        })
    }
    fn read_line(&mut self, max: usize) -> String {
        let text = with(&self.log, |s| match s.next() {
            None => s.end(),
            Some((_, "line", rest)) => unquote(rest).unwrap_or_else(|| s.diverge("<a line the replay cannot read>".into())),
            Some(_) => s.diverge("<the game reads a line>".into()),
        });
        self.line.start();
        for c in text.chars() {
            self.line.key(Key::Char(c), max);
        }
        self.line.key(Key::Enter, max);
        self.line.line()
    }
    fn flush(&mut self) {}
    fn key_pressed(&mut self) -> bool {
        with(&self.log, |s| match s.next() {
            None => s.end(),
            Some((_, "pressed", _)) => true,
            Some(_) => {
                s.idle("a key poll");
                false
            }
        })
    }
    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.line
    }
}

pub struct ReplayClock {
    pub log: Shared,
}
impl Clock for ReplayClock {
    fn now(&self) -> Timestamp {
        let last = self.log.borrow().clock;
        with(&self.log, |s| match (s.next(), last) {
            (Some((_, "clock", rest)), _) => parse_clock(rest).unwrap_or_else(|| s.diverge("<a clock line the replay cannot read>".into())),
            (_, Some(t)) => {
                s.idle("a clock reading");
                t
            }
            (_, None) => s.diverge("<the game reads the clock first>".into()),
        })
    }
    fn sleep(&mut self, _: u32) {}
}

pub fn finish(log: &Shared, result: Result<(), Box<dyn Any + Send>>) -> Stop {
    match result {
        Ok(()) => with(log, |s| match s.next() {
            None => Stop::Matched { lines: s.lines.len() },
            Some(_) => {
                let (line, log) = s.here();
                Stop::Diverged { line, log, replay: "<the game ended>".into() }
            }
        }),
        Err(p) => match p.downcast::<Stop>() {
            Ok(stop) => *stop,
            Err(p) => std::panic::resume_unwind(p),
        },
    }
}

fn parse_clock(rest: &str) -> Option<Timestamp> {
    let (time, date) = rest.split_once(' ')?;
    let (hms, hundredths) = time.split_once('.')?;
    let t: Vec<u8> = hms.split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let d: Vec<u16> = date.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [hour, minute, second]: [u8; 3] = t.try_into().ok()?;
    let [year, month, day]: [u16; 3] = d.try_into().ok()?;
    Some(Timestamp { year, month: month as u8, day: day as u8, hour, minute, second, hundredths: hundredths.parse().ok()? })
}

pub fn parse_key(text: &str) -> Option<Key> {
    let arg = |name: &str| text.strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')');
    match text {
        "Enter" => return Some(Key::Enter),
        "Esc" => return Some(Key::Esc),
        "Backspace" => return Some(Key::Backspace),
        "Home" => return Some(Key::Home),
        "Del" => return Some(Key::Del),
        _ => {}
    }
    if let Some(n) = arg("F") {
        return n.parse().ok().map(Key::F);
    }
    if let Some(b) = arg("Other") {
        return b.parse().ok().map(Key::Other);
    }
    let c = unescape(arg("Char")?.strip_prefix('\'')?.strip_suffix('\'')?)?;
    let mut chars = c.chars();
    let one = chars.next()?;
    chars.next().is_none().then_some(Key::Char(one))
}

pub fn unquote(text: &str) -> Option<String> {
    unescape(text.strip_prefix('"')?.strip_suffix('"')?)
}

fn unescape(s: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next()? {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            '0' => '\0',
            q @ ('\\' | '\'' | '"') => q,
            'u' => {
                let hex: String = chars.by_ref().skip(1).take_while(|&c| c != '}').collect();
                char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?
            }
            _ => return None,
        });
    }
    Some(out)
}
