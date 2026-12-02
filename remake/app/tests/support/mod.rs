//! Fakes for the ports (docs/test-strategy.md section 1).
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
        self.slept.push(ms); // recorded; time stays where the test put it
    }
}

/// The bytes `adapter-terminal` gives as `Key::Other` (R28), the set of its `keys::is_other_byte` (the app's tests cannot
/// depend on an adapter): Ctrl+letter 01h to 1Ah but Ctrl+C (interrupt), H, I and M (Backspace, Home, Enter); 1Ch to 1Fh, 7Fh
/// and 83h (Ctrl+\ ] 6 -, Ctrl+Backspace, Ctrl+2); and scan + 80h of Shift+Tab, the Alt letters, the arrows, Ins, End, PgUp,
/// PgDn, Shift, Ctrl and Alt F1 to F10, Ctrl+Left, Right, End, PgDn, Home and Alt+1 to 8. Never 80h to 82h or 84h (R48) nor a
/// code with its own variant.
pub fn is_other_code(b: u8) -> bool {
    matches!(b, 0x01..=0x1A if !matches!(b, 0x03 | 0x08 | 0x09 | 0x0D))
        || matches!(b, 0x1C..=0x1F | 0x7F | 0x83 | 0x8F..=0x99 | 0x9E..=0xA6 | 0xAC..=0xB2)
        || matches!(b, 0xC8 | 0xC9 | 0xCB | 0xCD | 0xCF..=0xD2 | 0xD4..=0xF1 | 0xF3..=0xFF)
}

#[derive(Clone)]
pub enum Entry {
    /// A key typed after the read starts, so no flush drops it; once `key_pressed` has seen it, it is `Pending`.
    Key(Key),
    /// No key within the wait; on a timed input the clock moves by the whole wait.
    Timeout,
    /// On a timed input: the key arrives `ms` milliseconds into the wait, and the clock moves by that much.
    KeyAfter(u32, Key),
    Line(String),
    /// A key typed before the read that takes it, or one a poll has seen, still pending: `flush` drops it, `next_key` returns
    /// it at once.
    Pending(Key),
}
pub struct FakeInput {
    script: VecDeque<Entry>,
    pub consumed: usize,
    /// Each `wait_ms` that `next_key` was given, in order.
    pub waits: Vec<u32>,
    /// On a timed input, the clock's milliseconds at the start of each `next_key`, in order.
    pub read_at: Vec<u32>,
    clock: Option<ScriptedClock>,
    /// How many times `flush` was called.
    pub flushes: usize,
    /// `Input`'s buffer, under the name editor's key-by-key reads (a scripted `Line` is the line as read, so it bypasses it).
    line: CrtLine,
}
impl FakeInput {
    pub fn new(script: Vec<Entry>) -> Self {
        Self { script: script.into(), consumed: 0, waits: vec![], read_at: vec![], clock: None, flushes: 0, line: CrtLine::default() }
    }
    /// An input whose waits pass time on `clock` (UC6 fix round 1): a timeout moves it by the wait, a `KeyAfter` by its delay.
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
            assert!(is_other_code(b), "FakeInput: Other({b:#04X}) is not a byte the terminal adapter gives (KOM-237)");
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
                // R28 (KOM-108): the line holds what `Key::Char` can be, never a control code
                assert!(!s.chars().any(char::is_control), "FakeInput: line {s:?} holds a control code, which the port never returns");
                // R28 (PR-148 r1 QUAL 1): both line editors drop what `is_line_char` refuses
                assert!(s.chars().all(is_line_char), "FakeInput: line {s:?} holds a character outside the line rule");
                s
            }
            // R69: Esc ends an amount read as cancelled, as the terminal's line editor does
            Entry::Key(Key::Esc) if self.line.key(Key::Esc, max) => self.line.line(),
            Entry::Key(_) | Entry::KeyAfter(..) | Entry::Timeout | Entry::Pending(_) => {
                panic!("FakeInput: a key was scripted, read_line was called")
            }
        }
    }
    /// Drops the pending keys at the front of the script and only those (R28, KOM-131 F2): a `Key` is typed after the read
    /// starts, so no flush can drop it.
    fn flush(&mut self) {
        while let Some(Entry::Pending(_)) = self.script.front() {
            self.script.pop_front();
            self.consumed += 1;
        }
        self.flushes += 1;
    }
    /// R28: a poll never waits and never reads. A `Pending` or `Key` entry is a key already typed, so it is waiting and stays,
    /// now `Pending`: like `TerminalInput`'s held key, a flush drops it. A `Timeout` entry is one poll that finds none and is
    /// used up. A `KeyAfter` (a key during a wait) or a `Line` cannot answer a poll, so they fail the test.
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
    pub cues: Vec<SoundCue>,
}
impl Presenter for FakePresenter {
    fn show(&mut self, view: View) {
        self.views.push(view);
    }
    fn cue(&mut self, cue: SoundCue) {
        self.cues.push(cue);
    }
}

/// One call of `Speaker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Sound(u16),
    NoSound,
}

/// Records each `Speaker` call, with the milliseconds of `clock` when it has one (KOM-143). R28: `Speaker` returns nothing,
/// and its adapters (`PcSpeaker`, `TerminalSpeaker`) take every `u16` in any state, so there is nothing for this fake to refuse.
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
}

/// Returns the id and its parameters as text: `7:1,x`. Like `MessagesUk`, an id outside the catalogue it is given is
/// `UnknownId` (R28, KOM-115 F3).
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

/// Scripted `HighScoreRepository`: one result per table number, and `assert_done` fails on one never loaded (R28, KOM-115 F3).
/// A save is kept and served by the next load of its number, as the adapter's `.TXT` is; `failing_saves` scripts the saves
/// that fail, in order.
/// It refuses what `adapter-highscores` never returns or accepts: a name over 10 or a date over 8 characters, a control
/// character, a bidi override or a character outside the score characters (R29 name characters and CP866) in either, the
/// same table number twice, a size of 660 or over 661, a length byte within its field, a row past 14 or another field, a
/// format line past 17, and a save failure other than `Unwritable` (the app never makes a table the writer refuses).
#[derive(Default)]
pub struct FakeScores {
    script: HashMap<u8, Result<ScoreTable, ScoreProblem>>,
    loaded: RefCell<HashSet<u8>>,
    failing: RefCell<VecDeque<SaveProblem>>,
    /// Every save, in order, failed ones included.
    pub saves: RefCell<Vec<(u8, ScoreTable)>>,
    kept: RefCell<HashMap<u8, ScoreTable>>,
}
impl FakeScores {
    pub fn new(script: Vec<(u8, Result<ScoreTable, ScoreProblem>)>) -> Self {
        let mut numbers = HashSet::new();
        for (n, result) in &script {
            assert!(numbers.insert(*n), "FakeScores: table {n} scripted twice");
            match result {
                Ok(table) => table.rows.iter().for_each(|r| check_row(*n, r)),
                Err(p) => check_problem(*n, p),
            }
        }
        Self { script: script.into_iter().collect(), ..Self::default() }
    }
    /// The next saves fail with `problems`, in order.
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
/// Every character `rec` can give: the 256 CP866 bytes decoded by `encoding_rs`, then passed through `printable::glyphs`
/// (bytes 00-1F and 7F as their pictures; FF is U+00A0, the no-break space). Written out because `app` may have no
/// dev-dependency (check 3); the same list as `adapter_highscores::REC_CHARS`.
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
        // the signature, 15 rows and the end after the last LF; 0 is a file over the size cap
        ScoreProblem::BadFormat { line } => assert!(line <= TABLE_ROWS + 2, "FakeScores: table {n} has no line {line}"),
        ScoreProblem::NotAFile | ScoreProblem::Unreadable => {}
    }
}
impl HighScoreRepository for FakeScores {
    fn load(&self, table_number: u8) -> Result<ScoreTable, ScoreProblem> {
        if let Some(t) = self.kept.borrow().get(&table_number) {
            return Ok(t.clone());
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

/// Scripted `RandomSource`: the same contract as the domain's `ScriptedRolls`, which `app` tests cannot share (two crates).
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

/// R28 (PR-105 QUAL 1 and 2): `RandomReal` returns `seed / 2^32` for a 32-bit seed. The seed is rebuilt from the exponent
/// (`80h - k`, `k` 0..31) and the mantissa, re-encoded as `adapter-random` does (`1462:0E65`-`0E81`), and compared byte for byte.
fn is_random_real(r: domain::real48::Real48) -> bool {
    let b = r.to_bytes();
    if !(0x61..=0x80).contains(&b[0]) {
        return b == [0; 6];
    }
    let m = u32::from_le_bytes([b[2], b[3], b[4], b[5]]) | 0x8000_0000;
    random_real_of(m >> (0x80 - b[0])) == r
}

/// The encoding of `OriginalRandom::random_real` (`remake/adapter-random/src/lib.rs`), which a test crate cannot depend on.
pub fn random_real_of(seed: u32) -> domain::real48::Real48 {
    if seed == 0 {
        return domain::real48::Real48::ZERO;
    }
    let k = seed.leading_zeros();
    let m = seed << k;
    domain::real48::Real48::from_regs(0x80 - k as u16, m as u16, (m >> 16) as u16 & 0x7FFF)
}

/// A `Clock` on virtual time (UC6): it starts at a given moment, and only `sleep` and the waits of a `FakeInput::timed` move it.
/// R28: like `SystemClock` (`localtime_r`) it gives only real dates and times: the start is checked field by field, with the
/// Gregorian month length and a year from 1970. It refuses to cross midnight, which no UC6 test needs.
#[derive(Clone)]
pub struct ScriptedClock {
    date: (u16, u8, u8),
    /// milliseconds since midnight of `date`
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
    /// Milliseconds since midnight, finer than `now()`'s hundredths.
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

/// The catalogue ids of `views`, in print order.
pub fn flat_ids(views: &[View]) -> Vec<&'static str> {
    views.iter().flat_map(|v| v.ids()).map(|id| id.0).collect()
}

/// The parameters of every piece with catalogue id `id` in `views`, in order.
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

/// The `MessageBox` views of `views`, as (title, text).
pub fn boxes(views: &[View]) -> Vec<(Line, Line)> {
    views
        .iter()
        .filter_map(|v| match v {
            View::MessageBox { title, text } => Some((title.clone(), text.clone())),
            _ => None,
        })
        .collect()
}

/// KOM-177: the race's draws after the field, in which lane 1 alone finishes. Sweep 1 moves every lane once and stops lanes 2
/// to 4 (drop-out U = 0); sweep 2 draws their mishaps `Roll(3)` = 1, 2, 3; then lane 1 moves by exactly 1 a tick (U = 0,
/// `Random(2)` = 1), laps on every 67th sweep (Round(3 + 67) = 70) and finishes its 4th lap at sweep 268.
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

/// KOM-257: runs `run` with a presenter and `draws` held outside the unwind, until the input runs out at a box's key read. Checks
/// that it stopped there, that the box up is `want`, and that every scripted draw was made (the `Drop` check is skipped while
/// panicking, so it is made here).
pub fn stop_at_box(draws: &[Draw], want: View, run: impl FnOnce(&mut FakePresenter, &mut ScriptedRandom)) {
    let mut presenter = FakePresenter::default();
    let mut random = ScriptedRandom::new(draws);
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&mut presenter, &mut random))).expect_err("no further key read");
    assert!(e.downcast_ref::<String>().is_some_and(|m| m.contains("keys ran out")), "{:?}", e.downcast_ref::<String>());
    assert_eq!(presenter.views.last(), Some(&want), "the box that waits");
    random.finish();
}
