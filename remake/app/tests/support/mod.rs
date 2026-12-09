use app::ports::*;
use domain::high_scores::{is_name_char, ScoreRow, ScoreTable, TABLE_ROWS};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};

pub struct FakeClock {
    pub time: Timestamp,
    pub slept: Vec<u32>,
}
impl FakeClock {
    pub fn new(time: Timestamp) -> Self {
        Self { time, slept: vec![] }
    }
}
impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        self.time
    }
    fn sleep(&mut self, ms: u32) {
        self.slept.push(ms);
    }
}

pub fn is_other_code(b: u8) -> bool {
    matches!(b, 0x01..=0x1A if !matches!(b, 0x03 | 0x08 | 0x09 | 0x0D))
        || matches!(b, 0x1C..=0x1F | 0x7F | 0x83 | 0x8F..=0x99 | 0x9E..=0xA6 | 0xAC..=0xB2)
        || matches!(b, 0xC8 | 0xC9 | 0xCB | 0xCD | 0xCF..=0xD2 | 0xD4..=0xF1 | 0xF3..=0xFF)
}

#[derive(Clone)]
pub enum Entry {
    Key(Key),
    Timeout,
    KeyAfter(u32, Key),
    Line(String),
    Pending(Key),
}
pub struct FakeInput {
    script: VecDeque<Entry>,
    pub consumed: usize,
    pub waits: Vec<u32>,
    pub read_at: Vec<u32>,
    clock: Option<ScriptedClock>,
    pub flushes: usize,
    line: CrtLine,
}
impl FakeInput {
    pub fn new(script: Vec<Entry>) -> Self {
        Self { script: script.into(), consumed: 0, waits: vec![], read_at: vec![], clock: None, flushes: 0, line: CrtLine::default() }
    }
    pub fn timed(script: Vec<Entry>, clock: &ScriptedClock) -> Self {
        Self { clock: Some(clock.clone()), ..Self::new(script) }
    }
    fn take(&mut self) -> Entry {
        let e = self.script.pop_front().unwrap_or_else(|| {
            panic!("FakeInput: keys ran out after {} entries", self.consumed)
        });
        self.consumed += 1;
        e
    }
    pub fn assert_done(&self) {
        assert!(self.script.is_empty(), "FakeInput: {} entries unused", self.script.len());
    }
}
impl PlayerInput for FakeInput {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        self.waits.push(wait_ms);
        if let Some(c) = &self.clock {
            self.read_at.push(c.ms());
        }
        let (delay, key) = match self.take() {
            Entry::Key(k) | Entry::Pending(k) => (0, Some(k)),
            Entry::KeyAfter(ms, k) => {
                assert!(self.clock.is_some(), "FakeInput: KeyAfter needs a timed input");
                assert!(ms <= wait_ms, "FakeInput: a key after {ms} ms cannot come within a wait of {wait_ms} ms");
                (ms, Some(k))
            }
            Entry::Timeout => {
                assert!(wait_ms != u32::MAX, "FakeInput: a wait without a time limit does not time out");
                (wait_ms, None)
            }
            Entry::Line(_) => panic!("FakeInput: a line was scripted, next_key was called"),
        };
        if let Some(Key::F(n)) = key {
            assert!((1..=10).contains(&n), "FakeInput: F{n} is not a key the original reads (F1 to F10)");
        }
        if let Some(Key::Char(c)) = key {
            assert!(!c.is_control(), "FakeInput: Char({c:?}) is a control code, which the port never returns as a Char");
        }
        if let Some(Key::Other(b)) = key {
            assert!(is_other_code(b), "FakeInput: Other({b:#04X}) is not a byte the terminal adapter gives");
        }
        if let Some(c) = &self.clock {
            c.advance(delay);
        }
        key
    }
    fn read_line(&mut self, max: usize) -> String {
        match self.take() {
            Entry::Line(s) => {
                assert!(s.chars().count() <= max, "FakeInput: line {s:?} is longer than max = {max}");
                assert!(!s.chars().any(char::is_control), "FakeInput: line {s:?} holds a control code, which the port never returns");
                assert!(s.chars().all(is_line_char), "FakeInput: line {s:?} holds a character outside the line rule");
                s
            }
            Entry::Key(Key::Esc) if self.line.key(Key::Esc, max) => self.line.line(),
            Entry::Key(_) | Entry::KeyAfter(..) | Entry::Timeout | Entry::Pending(_) => {
                panic!("FakeInput: a key was scripted, read_line was called")
            }
        }
    }
    fn flush(&mut self) {
        while let Some(Entry::Pending(_)) = self.script.front() {
            self.script.pop_front();
            self.consumed += 1;
        }
        self.flushes += 1;
    }
    fn key_pressed(&mut self) -> bool {
        match self.script.front_mut() {
            Some(e @ Entry::Key(_)) => {
                if let Entry::Key(k) = *e {
                    *e = Entry::Pending(k);
                }
                true
            }
            Some(Entry::Pending(_)) => true,
            Some(Entry::Timeout) => {
                self.take();
                false
            }
            Some(Entry::KeyAfter(..)) => panic!("FakeInput: a key during a wait was scripted, key_pressed was called"),
            Some(Entry::Line(_)) => panic!("FakeInput: a line was scripted, key_pressed was called"),
            None => panic!("FakeInput: keys ran out after {} entries", self.consumed),
        }
    }
    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.line
    }
}

#[derive(Default)]
pub struct FakePresenter {
    pub views: Vec<View>,
}
impl Presenter for FakePresenter {
    fn show(&mut self, view: View) {
        self.views.push(view);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Sound(u16),
    NoSound,
    Beep,
    On(bool),
}

#[derive(Default)]
pub struct FakeSpeaker {
    pub calls: Vec<(u32, Tone)>,
    clock: Option<ScriptedClock>,
}
impl FakeSpeaker {
    pub fn timed(clock: &ScriptedClock) -> Self {
        Self { calls: vec![], clock: Some(clock.clone()) }
    }
    pub fn tones(&self) -> Vec<Tone> {
        self.calls.iter().map(|&(_, t)| t).collect()
    }
    fn push(&mut self, tone: Tone) {
        let ms = self.clock.as_ref().map_or(0, ScriptedClock::ms);
        self.calls.push((ms, tone));
    }
}
impl Speaker for FakeSpeaker {
    fn sound(&mut self, hz: u16) {
        self.push(Tone::Sound(hz));
    }
    fn no_sound(&mut self) {
        self.push(Tone::NoSound);
    }
    fn beep(&mut self) {
        self.push(Tone::Beep);
    }
    fn set_on(&mut self, on: bool) {
        self.push(Tone::On(on));
    }
}

pub struct FakeMessages {
    known: HashSet<&'static str>,
}
impl FakeMessages {
    pub fn new(known: &[&'static str]) -> Self {
        Self { known: known.iter().copied().collect() }
    }
}
impl Messages for FakeMessages {
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        Ok(match p {
            Param::Int(i) => i.to_string(),
            Param::Text(t) => t.clone(),
            Param::Money(m) => format!("money({})", m.number()),
        })
    }
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        if !self.known.contains(id.0) {
            return Err(MessageError::UnknownId(id));
        }
        let p = params.iter().map(|p| self.param(p)).collect::<Result<Vec<_>, _>>()?;
        Ok(format!("{}:{}", id.0, p.join(",")))
    }
}

#[derive(Default)]
pub struct FakeScores {
    script: HashMap<u8, Result<ScoreTable, ScoreProblem>>,
    loaded: RefCell<HashSet<u8>>,
    failing: RefCell<VecDeque<SaveProblem>>,
    pub saves: RefCell<Vec<(u8, ScoreTable)>>,
    kept: RefCell<HashMap<u8, ScoreTable>>,
}
impl FakeScores {
    pub fn new(script: Vec<(u8, Result<ScoreTable, ScoreProblem>)>) -> Self {
        let mut numbers = HashSet::new();
        for (n, result) in &script {
            assert!(numbers.insert(*n), "FakeScores: table {n} scripted twice");
            match result {
                Ok(table) => table.rows.iter().for_each(|r| {
                    check_row(*n, r);
                    assert_eq!(r.shipped, None, "FakeScores: table {n} scripts a shipped row");
                }),
                Err(p) => check_problem(*n, p),
            }
        }
        Self { script: script.into_iter().collect(), ..Self::default() }
    }
    pub fn failing_saves(self, problems: Vec<SaveProblem>) -> Self {
        for p in &problems {
            assert_eq!(*p, SaveProblem::Unwritable, "FakeScores: {p:?} is never given for a table the app makes");
        }
        *self.failing.borrow_mut() = problems.into();
        self
    }
    pub fn assert_done(&self) {
        let loaded = self.loaded.borrow();
        let unused: Vec<_> = self.script.keys().filter(|n| !loaded.contains(n)).collect();
        assert!(unused.is_empty(), "FakeScores: tables {unused:?} never loaded");
        let failing = self.failing.borrow();
        assert!(failing.is_empty(), "FakeScores: save failures {failing:?} never used");
    }
}
const REC_CHARS: &str = "␀☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼ !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~⌂АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмноп░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀рстуфхцчшщъыьэюяЁёЄєЇїЎў°∙·√№¤■\u{a0}";
fn check_text(n: u8, what: &str, text: &str, max: usize) {
    assert!(text.chars().count() <= max, "FakeScores: table {n} {what} {text:?} is longer than {max}");
    assert!(!text.chars().any(char::is_control), "FakeScores: table {n} {what} {text:?} has a control character");
    assert!(!text.chars().any(|c| matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')), "FakeScores: table {n} {what} {text:?} has a bidi override");
    let outside: String = text.chars().filter(|&c| !is_name_char(c) && !REC_CHARS.contains(c)).collect();
    assert!(outside.is_empty(), "FakeScores: table {n} {what} {text:?} has {outside:?}, outside the score characters");
}
fn check_row(n: u8, row: &ScoreRow) {
    check_text(n, "name", &row.name, 10);
    check_text(n, "date", &row.date, 8);
}
fn check_problem(n: u8, p: &ScoreProblem) {
    match *p {
        ScoreProblem::BadSize(size) => assert!(size != 660 && size <= 661, "FakeScores: table {n} size {size} is never refused"),
        ScoreProblem::BadText { row, field, len } => {
            let max = match field {
                "name" => 10,
                "date" => 8,
                _ => panic!("FakeScores: table {n} has no field {field:?}"),
            };
            assert!(row < TABLE_ROWS, "FakeScores: table {n} has no row {row}");
            assert!(len > max, "FakeScores: table {n} {field} length {len} is within its field");
        }
        ScoreProblem::BadFormat { line } => assert!(line <= TABLE_ROWS + 2, "FakeScores: table {n} has no line {line}"),
        ScoreProblem::NotAFile | ScoreProblem::Unreadable => {}
    }
}
impl HighScoreRepository for FakeScores {
    fn load(&self, table_number: u8) -> Result<ScoreTable, ScoreProblem> {
        if let Some(t) = self.kept.borrow().get(&table_number) {
            let mut t = t.clone();
            t.rows.iter_mut().for_each(|r| r.shipped = None);
            return Ok(t);
        }
        let result = self.script.get(&table_number).unwrap_or_else(|| panic!("FakeScores: table {table_number} not scripted"));
        self.loaded.borrow_mut().insert(table_number);
        result.clone()
    }
    fn save(&self, table_number: u8, table: &ScoreTable) -> Result<(), SaveProblem> {
        table.rows.iter().for_each(|r| check_row(table_number, r));
        self.saves.borrow_mut().push((table_number, table.clone()));
        if let Some(p) = self.failing.borrow_mut().pop_front() {
            return Err(p);
        }
        self.kept.borrow_mut().insert(table_number, table.clone());
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Draw {
    Random { n: u16, value: u16 },
    Real(domain::real48::Real48),
}
pub struct ScriptedRandom {
    script: VecDeque<Draw>,
    drawn: usize,
}
impl ScriptedRandom {
    pub fn new(script: &[Draw]) -> Self {
        Self { script: script.iter().copied().collect(), drawn: 0 }
    }
    fn next(&mut self, what: &str) -> Draw {
        let d = self.script.pop_front().unwrap_or_else(|| panic!("ScriptedRandom: extra draw {what} after {} draws", self.drawn));
        self.drawn += 1;
        d
    }
    pub fn finish(&mut self) {
        let left = std::mem::take(&mut self.script);
        assert!(left.is_empty(), "ScriptedRandom: {} entries unused: {left:?}", left.len());
    }
}
impl Drop for ScriptedRandom {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.finish();
        }
    }
}
impl domain::rolls::Rolls for ScriptedRandom {
    fn random(&mut self, n: u16) -> u16 {
        match self.next(&format!("random({n})")) {
            Draw::Random { n: want, value } => {
                assert_eq!(n, want, "ScriptedRandom: draw {} asked random({n}), script has random({want})", self.drawn);
                assert!(value < n || (n == 0 && value == 0), "ScriptedRandom: value {value} is not below n = {n}");
                value
            }
            Draw::Real(_) => panic!("ScriptedRandom: draw {} asked random({n}), script has random_real", self.drawn),
        }
    }
    fn random_real(&mut self) -> domain::real48::Real48 {
        match self.next("random_real") {
            Draw::Real(r) => {
                assert!(is_random_real(r), "ScriptedRandom: draw {} scripted {:02x?}, which RandomReal never returns", self.drawn, r.to_bytes());
                r
            }
            Draw::Random { n, .. } => panic!("ScriptedRandom: draw {} asked random_real, script has random({n})", self.drawn),
        }
    }
}
impl RandomSource for ScriptedRandom {}

fn is_random_real(r: domain::real48::Real48) -> bool {
    let b = r.to_bytes();
    if !(0x61..=0x80).contains(&b[0]) {
        return b == [0; 6];
    }
    let m = u32::from_le_bytes([b[2], b[3], b[4], b[5]]) | 0x8000_0000;
    random_real_of(m >> (0x80 - b[0])) == r
}

pub fn random_real_of(seed: u32) -> domain::real48::Real48 {
    if seed == 0 {
        return domain::real48::Real48::ZERO;
    }
    let k = seed.leading_zeros();
    let m = seed << k;
    domain::real48::Real48::from_regs(0x80 - k as u16, m as u16, (m >> 16) as u16 & 0x7FFF)
}

#[derive(Clone)]
pub struct ScriptedClock {
    date: (u16, u8, u8),
    ms: std::rc::Rc<std::cell::Cell<u32>>,
}
impl ScriptedClock {
    pub fn new(start: Timestamp) -> Self {
        let t = start;
        let leap = t.year % 4 == 0 && (t.year % 100 != 0 || t.year % 400 == 0);
        let days = match t.month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        assert!(t.year >= 1970, "ScriptedClock: year {} is before 1970", t.year);
        assert!((1..=12).contains(&t.month), "ScriptedClock: month {} is out of range", t.month);
        assert!(t.day >= 1 && t.day <= days, "ScriptedClock: day {} of {}-{} is out of range", t.day, t.year, t.month);
        assert!(t.hour < 24 && t.minute < 60 && t.second < 60 && t.hundredths < 100, "ScriptedClock: {t:?} has a time out of range");
        let ms = ((u32::from(t.hour) * 60 + u32::from(t.minute)) * 60 + u32::from(t.second)) * 1000 + u32::from(t.hundredths) * 10;
        Self { date: (t.year, t.month, t.day), ms: std::rc::Rc::new(std::cell::Cell::new(ms)) }
    }
    pub fn ms(&self) -> u32 {
        self.ms.get()
    }
    pub fn advance(&self, ms: u32) {
        let to = self.ms.get().checked_add(ms).filter(|&m| m < 86_400_000);
        self.ms.set(to.unwrap_or_else(|| panic!("ScriptedClock: moving {ms} ms crosses midnight, which is not modelled")));
    }
}
impl Clock for ScriptedClock {
    fn now(&self) -> Timestamp {
        let ms = self.ms.get();
        let s = ms / 1000;
        let (year, month, day) = self.date;
        Timestamp { year, month, day, hour: (s / 3600) as u8, minute: (s / 60 % 60) as u8, second: (s % 60) as u8, hundredths: (ms % 1000 / 10) as u8 }
    }
    fn sleep(&mut self, ms: u32) {
        self.advance(ms);
    }
}

pub fn flat_ids(views: &[View]) -> Vec<&'static str> {
    views.iter().flat_map(|v| v.ids()).map(|id| id.0).collect()
}

pub fn params_of(views: &[View], id: &str) -> Vec<Vec<Param>> {
    let lines = views.iter().flat_map(|v| match v {
        View::Text(l) => vec![l.clone()],
        View::MessageBox { title, text } => vec![title.clone(), text.clone()],
        View::Panel(p) => p.stats.clone(),
        _ => vec![],
    });
    lines
        .flat_map(|l| l.0)
        .filter_map(|piece| match piece {
            Piece::Msg(i, params) if i.0 == id => Some(params),
            _ => None,
        })
        .collect()
}

pub fn boxes(views: &[View]) -> Vec<(Line, Line)> {
    views
        .iter()
        .filter_map(|v| match v {
            View::MessageBox { title, text } => Some((title.clone(), text.clone())),
            _ => None,
        })
        .collect()
}

pub fn one_horse_race() -> Vec<Draw> {
    let zero = Draw::Real(random_real_of(0));
    let lane1 = [zero, Draw::Random { n: 2, value: 1 }, Draw::Real(random_real_of(0xFFFF_FFFF))];
    let stop = [zero, Draw::Random { n: 2, value: 0 }, zero];
    let mut d = [lane1, stop, stop, stop].concat();
    d.extend(lane1);
    d.extend((0..3).map(|value| Draw::Random { n: 3, value }));
    for _ in 3..=67 * 4 {
        d.extend(lane1);
    }
    d
}

pub fn stop_at_box(draws: &[Draw], want: View, run: impl FnOnce(&mut FakePresenter, &mut ScriptedRandom)) {
    let mut presenter = FakePresenter::default();
    let mut random = ScriptedRandom::new(draws);
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&mut presenter, &mut random))).expect_err("no further key read");
    assert!(e.downcast_ref::<String>().is_some_and(|m| m.contains("keys ran out")), "{:?}", e.downcast_ref::<String>());
    assert_eq!(presenter.views.last(), Some(&want), "the box that waits");
    random.finish();
}
