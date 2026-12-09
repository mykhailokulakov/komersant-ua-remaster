use super::replay::{ran_out, replay, ReplayInput};
use super::run::Run;
use adapter_random::OriginalRandom;
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::{Cell, Screen};
use app::ports::{CrtLine, Key, MessageError, MessageId, Messages, Param, PlayerInput, Presenter, RandomSource, View};
use app::ports::{MONEY_ENDING, NO_LIMIT};
use domain::money::{Magnitude, MoneyText};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::ops::RangeInclusive;
use std::panic::resume_unwind;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}


fn russian_rows() -> &'static HashMap<String, String> {
    static ROWS: OnceLock<HashMap<String, String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let read = |f: &str| std::fs::read_to_string(root().join("spec/catalogue").join(f)).unwrap_or_else(|e| panic!("spec/catalogue/{f}: {e}"));
        let parts: Vec<(&str, String)> = ["part1.tsv", "part2.tsv", "part3.tsv", "remake.tsv"].into_iter().map(|f| (f, read(f))).collect();
        let parts: Vec<(&str, &str)> = parts.iter().map(|(f, t)| (*f, t.as_str())).collect();
        load_russian(&parts, &read("ru.tsv")).unwrap_or_else(|e| panic!("{e}"))
    })
}

pub fn load_russian(parts: &[(&str, &str)], ru: &str) -> Result<HashMap<String, String>, String> {
    use catalogue::{REMAKE_NONE, REMAKE_PART, REMAKE_PREFIX, RU_PART};
    adapter_messages::MessagesUk::from_parts(parts).map_err(|e| e.0)?;
    let (mut rows, mut listing) = (HashMap::new(), Vec::new());
    for (file, text) in parts {
        for id in text.lines().skip(1).map(|l| unescape(l.split('\t').next().unwrap()).unwrap()) {
            match (*file == REMAKE_PART, id.starts_with(REMAKE_PREFIX)) {
                (true, true) => drop(rows.insert(id, REMAKE_NONE.to_string())),
                (false, false) => listing.push(id),
                (true, false) => return Err(format!("{file}: {id} is not a remake-only id")),
                (false, true) => return Err(format!("{file}: {id} is a remake-only id outside {REMAKE_PART}")),
            }
        }
    }
    let ru = catalogue::parse_ru(ru).map_err(|e| e.to_string())?;
    for (n, ((id, cell), want)) in ru.iter().zip(&listing).enumerate() {
        if id != want {
            return Err(format!("{RU_PART} line {}: id {id:?}, want {want:?}", n + 2));
        }
        rows.insert(id.clone(), cell.clone());
    }
    if ru.len() != listing.len() {
        return Err(format!("{RU_PART}: {} rows, want {}, one per row of the parts", ru.len(), listing.len()));
    }
    Ok(rows)
}

pub fn russian_row(id: &str) -> Option<String> {
    russian_rows().get(id).cloned()
}

pub fn unescape(cell: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = cell.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('x') => {
                let hex: String = chars.by_ref().take(2).collect();
                match u8::from_str_radix(&hex, 16) {
                    Ok(b) if hex.len() == 2 && hex.chars().all(|h| h.is_ascii_hexdigit()) => out.push(char::from(b)),
                    _ => return Err(format!("bad \\x escape in {cell:?}")),
                }
            }
            Some(x) => return Err(format!("unknown escape \\{x} in {cell:?}")),
            None => return Err(format!("trailing backslash in {cell:?}")),
        }
    }
    Ok(out)
}

const ENDINGS: [&str; 3] = ["str_0db6_0ad2", "str_0db6_0ad5", "str_0db6_0ad8"];
const MONEY_WORDS: [&str; 5] = ["str_0db6_0afb", "str_0db6_0b02", "str_0db6_0b0b", "str_0db6_0b10", "str_0db6_0b16"];

fn ending_index(n: i64) -> usize {
    match n.unsigned_abs() % 10 {
        1 => 0,
        2..=4 => 1,
        _ => 2,
    }
}

pub struct RussianRows;
impl RussianRows {
    fn money(&self, m: &MoneyText) -> String {
        let row = |id: &str| russian_rows()[id].as_str();
        let [grobl, short, mln, mlrd, trln] = MONEY_WORDS;
        let mut out = String::from(m.number());
        match m.magnitude() {
            Magnitude::Million => out.push_str(row(mln)),
            Magnitude::Billion => out.push_str(row(mlrd)),
            Magnitude::Trillion => out.push_str(row(trln)),
            Magnitude::Units { .. } | Magnitude::Exponent => {}
        }
        if m.unit() {
            match m.magnitude() {
                Magnitude::Units { printed } => {
                    out.push_str(row(grobl));
                    out.push_str(row(ENDINGS[ending_index(i64::from(printed))]));
                }
                _ => out.push_str(row(short)),
            }
        }
        out
    }
}
impl Messages for RussianRows {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        if let (MONEY_ENDING, [Param::Int(n)]) = (id, params) {
            return Ok(russian_rows()[ENDINGS[ending_index(*n)]].clone());
        }
        let mut out = russian_row(id.0).ok_or(MessageError::UnknownId(id))?;
        for p in params {
            out.push_str(&self.param(p)?);
        }
        Ok(out)
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        Ok(match p {
            Param::Int(i) => i.to_string(),
            Param::Text(t) => t.clone(),
            Param::Money(m) => self.money(m),
        })
    }
}


pub fn page_text(dump: &[u8]) -> Vec<Vec<char>> {
    let decoded = screen::decode(dump).unwrap_or_else(|e| panic!("a page of {} bytes", e.0));
    decoded
        .text
        .iter()
        .enumerate()
        .map(|(r, row)| {
            row.chars()
                .enumerate()
                .map(|(c, ch)| match dump[2 * (80 * r + c)] {
                    0 => ' ',
                    b @ (0x01..=0x1F | 0x7F) => printable::glyphs(&char::from(b).to_string()).chars().next().unwrap(),
                    _ => ch,
                })
                .collect()
        })
        .collect()
}

#[derive(Clone)]
pub struct Page {
    pub text: Vec<Vec<char>>,
    pub attrs: Vec<[u8; 80]>,
}

pub fn recorded_pages(run: &Run) -> BTreeMap<usize, Page> {
    let mut pages = BTreeMap::new();
    let dumps = run.dir.join("dumps");
    for entry in std::fs::read_dir(&dumps).unwrap_or_else(|e| panic!("{}: {e}", dumps.display())) {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "bin") {
            let stem = path.file_stem().unwrap().to_str().unwrap();
            let n: usize = stem.parse().unwrap();
            let dump = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let decoded = screen::decode(&dump).unwrap_or_else(|e| panic!("a page of {} bytes", e.0));
            let attrs_file = run.dir.join(format!("screens/{stem}.attrs"));
            assert_eq!(decoded.attr_block(), std::fs::read_to_string(&attrs_file).unwrap_or_else(|e| panic!("{}: {e}", attrs_file.display())), "{}", attrs_file.display());
            pages.insert(n, Page { text: page_text(&dump), attrs: decoded.attrs });
        }
    }
    pages
}

pub fn attribute(c: Cell) -> u8 {
    (c.fg & 0x8F) | ((c.bg & 7) << 4)
}


#[derive(Clone)]
pub struct Shown {
    pub ru: Screen,
    pub uk: Screen,
    pub ru_under: Option<Screen>,
    pub uk_under: Option<Screen>,
    pub open_box: Option<View>,
    pub open_phone: Option<View>,
}

struct Drawn {
    ru: Canvas,
    uk: Canvas,
    uk_messages: adapter_messages::MessagesUk,
    main: Option<(Screen, Screen)>,
    open_box: Option<View>,
    open_phone: Option<View>,
    shown: BTreeMap<usize, Shown>,
    at: Vec<usize>,
}

impl Drawn {
    fn both(&mut self) -> [&mut Canvas; 2] {
        [&mut self.ru, &mut self.uk]
    }
    fn keep(&mut self, keys: usize) {
        if !self.at.contains(&keys) {
            return;
        }
        let shown = Shown {
            ru: self.ru.screen.clone(),
            uk: self.uk.screen.clone(),
            ru_under: self.ru.under_box.clone(),
            uk_under: self.uk.under_box.clone(),
            open_box: self.open_box.clone(),
            open_phone: self.open_phone.clone(),
        };
        self.shown.insert(keys, shown);
    }
}

type Shared = Rc<RefCell<Drawn>>;

struct DrawingPresenter(Shared);
impl Presenter for DrawingPresenter {
    fn show(&mut self, view: View) {
        let mut d = self.0.borrow_mut();
        let Drawn { ru, uk, uk_messages, .. } = &mut *d;
        ru.show(&view, &RussianRows).unwrap_or_else(|e| panic!("ru: {e:?} in {view:?}"));
        uk.show(&view, uk_messages).unwrap_or_else(|e| panic!("uk: {e:?} in {view:?}"));
        for c in d.both() {
            c.frames.clear();
            c.screen.take_shadow_frames();
        }
        match view {
            View::MessageBox { .. } => d.open_box = Some(view),
            View::Phone { .. } => d.open_phone = Some(view),
            View::RestoreScreen | View::MainScreen | View::MainScreenRestore => d.open_phone = None,
            _ => {}
        }
    }
}

struct DrawingScreen(Shared);
impl komersant::Screen for DrawingScreen {
    fn set_transition_mode(&self, mode: u8) {
        self.0.borrow_mut().both().into_iter().for_each(|c| c.transition_mode = mode);
    }
    fn set_pause_random(&self, random: Box<dyn RandomSource>) {
        self.0.borrow_mut().ru.pause_random = Some(random);
    }
    fn save_main(&self) {
        let mut d = self.0.borrow_mut();
        d.main = Some((d.ru.screen.clone(), d.uk.screen.clone()));
    }
    fn restore_main(&self) {
        let mut d = self.0.borrow_mut();
        if let Some((ru, uk)) = d.main.take() {
            (d.ru.screen, d.uk.screen) = (ru, uk);
            d.open_phone = None;
        }
    }
}

struct DrawingInput {
    inner: ReplayInput,
    drawn: Shared,
    line: CrtLine,
}
impl DrawingInput {
    fn key(&mut self) -> Key {
        self.drawn.borrow_mut().keep(self.inner.consumed());
        self.inner.next_key(NO_LIMIT).unwrap()
    }
}
impl PlayerInput for DrawingInput {
    fn next_key(&mut self, _wait_ms: u32) -> Option<Key> {
        let key = self.key();
        let mut d = self.drawn.borrow_mut();
        if d.uk.under_box.is_some() || d.ru.under_box.is_some() {
            d.both().into_iter().for_each(|c| c.close_box());
            d.open_box = None;
        }
        Some(key)
    }
    fn read_line(&mut self, max: usize) -> String {
        self.drawn.borrow_mut().both().into_iter().for_each(|c| c.start_entry());
        let mut line = std::mem::take(&mut self.line);
        line.start();
        loop {
            let key = self.key();
            let mut d = self.drawn.borrow_mut();
            let mut ru_line = line.clone();
            adapter_terminal::terminal::edit_line(&mut ru_line, key, max, &mut d.ru.screen);
            if adapter_terminal::terminal::edit_line(&mut line, key, max, &mut d.uk.screen) {
                let text = line.line();
                self.line = line;
                return text;
            }
        }
    }
    fn flush(&mut self) {
        self.inner.flush();
    }
    fn key_pressed(&mut self) -> bool {
        self.inner.key_pressed()
    }
    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.line
    }
}

pub fn shown_at_reads(run: &Run, last: usize, at: &[usize]) -> BTreeMap<usize, Shown> {
    let (inner, mut clock, _) = replay(run.keys[..last].to_vec());
    let drawn = Rc::new(RefCell::new(Drawn {
        ru: Canvas::default(),
        uk: Canvas::default(),
        uk_messages: adapter_messages::MessagesUk::new().unwrap(),
        main: None,
        open_box: None,
        open_phone: None,
        shown: BTreeMap::new(),
        at: at.to_vec(),
    }));
    let mut presenter = DrawingPresenter(drawn.clone());
    let mut input = DrawingInput { inner, drawn: drawn.clone(), line: CrtLine::default() };
    let screen = DrawingScreen(drawn.clone());
    let seed = run.seed;
    let mut random = |_| Box::new(OriginalRandom::new(seed)) as Box<dyn RandomSource>;
    let ports = super::play::Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, screen: &screen,
        month_end_probe: None, random: &mut random };
    match super::play::play_on(ports, &mut None) {
        Ok(()) => {}
        Err(p) if p.downcast_ref::<String>() == Some(&ran_out(last)) => {}
        Err(p) => resume_unwind(p),
    }
    let shown = std::mem::take(&mut drawn.borrow_mut().shown);
    shown
}


#[derive(Clone, Debug)]
pub struct Entry {
    pub line: usize,
    pub recording: String,
    pub dumps: Vec<usize>,
    pub rows: RangeInclusive<usize>,
    pub cols: RangeInclusive<usize>,
    pub cover: String,
}

impl Entry {
    fn covers(&self, recording: &str, dump: usize, row: usize, col: usize) -> bool {
        self.recording == recording && self.dumps.contains(&dump) && self.rows.contains(&row) && self.cols.contains(&col)
    }
}

fn range(s: &str, min: usize, max: usize) -> Result<RangeInclusive<usize>, String> {
    let (a, b) = s.split_once('-').unwrap_or((s, s));
    let (a, b): (usize, usize) = (a.parse().map_err(|_| format!("{s:?} is not a number"))?, b.parse().map_err(|_| format!("{s:?} is not a number"))?);
    if a < min || a > b || b > max {
        return Err(format!("{s:?} is not a range within {min}..{max}"));
    }
    Ok(a..=b)
}

fn dumps(s: &str) -> Result<Vec<usize>, String> {
    let mut out = vec![];
    for part in s.split(',') {
        let r = range(part, 0, usize::MAX)?;
        out.extend(r);
    }
    Ok(out)
}

pub fn cover_fault(cover: &str) -> Option<String> {
    let read = |p: &str| std::fs::read_to_string(root().join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    let found = if let Some(n) = cover.strip_prefix('R').filter(|n| n.parse::<u32>().is_ok()) {
        read("tracker/rulings.md").lines().any(|l| l.starts_with(&format!("## R{n} — ")))
    } else if let Some(heading) = cover.strip_prefix("§ ") {
        departure_sections().iter().any(|h| h == heading)
    } else if let Some(n) = cover.strip_prefix("KOM-").filter(|n| n.parse::<u32>().is_ok()) {
        match std::fs::read_to_string(root().join(format!("tracker/issues/KOM-{n}.md"))) {
            Ok(issue) => issue.lines().any(|l| l.starts_with("- **Status:**") && !l.contains("Done")),
            Err(_) => false,
        }
    } else {
        false
    };
    (!found).then(|| format!("{cover:?} is no ruling, no departure section and no open issue"))
}

pub fn departure_sections() -> Vec<String> {
    let text = std::fs::read_to_string(root().join("spec/departures.md")).expect("spec/departures.md");
    let mut inside = false;
    let mut out = vec![];
    for l in text.lines() {
        if let Some(h) = l.strip_prefix("## ") {
            inside = h == "Departures";
        } else if let Some(h) = l.strip_prefix("### ").filter(|_| inside) {
            out.push(h.to_string());
        }
    }
    out
}

pub fn read_unshown(text: &str) -> Result<Vec<(usize, String)>, Vec<String>> {
    let (mut out, mut faults) = (vec![], vec![]);
    for (i, l) in text.lines().enumerate().filter(|(_, l)| l.starts_with("none\t")) {
        let f: Vec<&str> = l.split('\t').collect();
        match f[..] {
            ["none", "-", "-", "-", cover, _] if cover.starts_with("§ ") => match cover_fault(cover) {
                None => out.push((i + 1, cover.to_string())),
                Some(e) => faults.push(format!("line {}: {e}", i + 1)),
            },
            _ => faults.push(format!("line {}: a none line is `none - - - § <heading> <why>`", i + 1)),
        }
    }
    if faults.is_empty() {
        Ok(out)
    } else {
        Err(faults)
    }
}

pub fn naming_faults(entries: &[Entry], unshown: &[(usize, String)]) -> Vec<String> {
    let mut faults = vec![];
    for heading in departure_sections() {
        let cover = format!("§ {heading}");
        let covers = entries.iter().any(|e| e.cover == cover);
        let named: Vec<usize> = unshown.iter().filter(|(_, c)| *c == cover).map(|(l, _)| *l).collect();
        match (covers, named.len()) {
            (true, 0) | (false, 1) => {}
            (false, 0) => faults.push(format!("{cover}: no entry and no none line names it")),
            (true, _) => faults.push(format!("{cover}: covers an entry and is named none at line {}", named[0])),
            (false, _) => faults.push(format!("{cover}: named none at lines {named:?}")),
        }
    }
    faults
}

pub fn read_list(text: &str) -> Result<Vec<Entry>, Vec<String>> {
    let (mut entries, mut faults) = (vec![], vec![]);
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.starts_with('#') && !l.starts_with("none\t") && !l.trim().is_empty()) {
        let line = i + 1;
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 6 {
            faults.push(format!("line {line}: {} fields, want 6", f.len()));
            continue;
        }
        let entry = dumps(f[1]).and_then(|d| Ok((d, range(f[2], 1, 25)?, range(f[3], 1, 80)?)));
        match entry {
            Ok((dumps, rows, cols)) => {
                faults.extend(cover_fault(f[4]).map(|e| format!("line {line}: {e}")));
                entries.push(Entry { line, recording: f[0].into(), dumps, rows, cols, cover: f[4].into() });
            }
            Err(e) => faults.push(format!("line {line}: {e}")),
        }
    }
    if faults.is_empty() {
        Ok(entries)
    } else {
        Err(faults)
    }
}

pub fn the_list() -> Vec<Entry> {
    read_list(&list_text()).unwrap_or_else(|f| panic!("tests/screens.tsv:\n{}", f.join("\n")))
}

pub fn the_unshown() -> Vec<(usize, String)> {
    read_unshown(&list_text()).unwrap_or_else(|f| panic!("tests/screens.tsv:\n{}", f.join("\n")))
}

fn list_text() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/screens.tsv")).unwrap()
}


fn row_chars(s: &Screen, row: usize) -> Vec<char> {
    s.row_text(row as u8).chars().collect()
}

pub fn frames(row: &str) -> String {
    row.chars().map(|c| if "┌┐┘└│╔╗╝╚║▒".contains(c) { c } else { ' ' }).collect()
}

#[derive(Clone, Copy)]
pub struct Diff {
    pub dump: usize,
    pub row: usize,
    pub col: usize,
    pub recorded: (char, u8),
    pub remake: (char, u8),
}

pub fn differences(pages: &BTreeMap<usize, Page>, shown: &BTreeMap<usize, Shown>) -> Vec<Diff> {
    let mut out = vec![];
    for (&dump, page) in pages {
        let screen = &shown.get(&dump).unwrap_or_else(|| panic!("no key read after {dump} keys")).ru;
        for row in 1..=25 {
            for col in 1..=80 {
                let cell = screen.cell(col as u8, row as u8);
                let recorded = (page.text[row - 1][col - 1], page.attrs[row - 1][col - 1]);
                let remake = (cell.ch, attribute(cell));
                if recorded != remake {
                    out.push(Diff { dump, row, col, recorded, remake });
                }
            }
        }
    }
    out
}

pub fn text_faults(recording: &str, pages: &BTreeMap<usize, Page>, shown: &BTreeMap<usize, Shown>, list: &[Entry]) -> Vec<String> {
    let diffs = differences(pages, shown);
    let mut faults = vec![];
    let mut run: Option<(Diff, usize, Vec<Diff>)> = None;
    let flush = |run: &mut Option<(Diff, usize, Vec<Diff>)>, faults: &mut Vec<String>| {
        if let Some((first, b, cells)) = run.take() {
            let text = |f: fn(&Diff) -> (char, u8)| -> (String, String) {
                (cells.iter().map(|d| f(d).0).collect(), cells.iter().map(|d| format!("{:02X}", f(d).1)).collect::<Vec<_>>().join(" "))
            };
            let ((rec, rec_a), (rem, rem_a)) = (text(|d| d.recorded), text(|d| d.remake));
            faults.push(format!(
                "{recording} dump {} row {} columns {}-{b}: recorded «{rec}» [{rec_a}], remake «{rem}» [{rem_a}]",
                first.dump, first.row, first.col
            ));
        }
    };
    for d in &diffs {
        if list.iter().any(|e| e.covers(recording, d.dump, d.row, d.col)) {
            continue;
        }
        match &mut run {
            Some((first, b, cells)) if first.dump == d.dump && first.row == d.row && *b + 1 == d.col => {
                *b = d.col;
                cells.push(*d);
            }
            _ => {
                flush(&mut run, &mut faults);
                run = Some((*d, d.col, vec![*d]));
            }
        }
    }
    flush(&mut run, &mut faults);
    for e in list.iter().filter(|e| e.recording == recording) {
        let hit = |dump: usize, rows: &RangeInclusive<usize>, cols: &RangeInclusive<usize>| {
            diffs.iter().any(|d| d.dump == dump && rows.contains(&d.row) && cols.contains(&d.col))
        };
        let stale = |why: String| format!("line {} ({recording}, {}): stale, {why}", e.line, e.cover);
        let (r1, r2, c1, c2) = (*e.rows.start(), *e.rows.end(), *e.cols.start(), *e.cols.end());
        for &d in &e.dumps {
            if !pages.contains_key(&d) {
                faults.push(stale(format!("dump {d} is not compared")));
            } else if !hit(d, &e.rows, &e.cols) {
                faults.push(stale(format!("no cell differs in dump {d}")));
            } else if !hit(d, &(r1..=r1), &e.cols) || !hit(d, &(r2..=r2), &e.cols) {
                faults.push(stale(format!("its first or last row does not differ in dump {d}")));
            } else if !hit(d, &e.rows, &(c1..=c1)) || !hit(d, &e.rows, &(c2..=c2)) {
                faults.push(stale(format!("its first or last column does not differ in dump {d}")));
            }
        }
    }
    faults
}

pub fn box_columns(title: &str, text: &str) -> (usize, usize) {
    let w = title.chars().count().max(text.chars().count()).min(74);
    let left = (76 - w) / 2 + 1;
    (left, left + w + 4)
}

pub fn box_faults(screen: &Screen, view: &View, m: &dyn Messages) -> Vec<String> {
    let View::MessageBox { title, text } = view else { return vec![format!("{view:?} is no message box")] };
    let (title, text) = (title.text(m).unwrap(), text.box_text(m).unwrap());
    let (left, right) = box_columns(&title, &text);
    let mut faults = vec![];
    let cell = |col: usize, row: usize| row_chars(screen, row)[col - 1];
    for (col, row, want) in [(left, 15, "┌╔"), (right, 15, "┐╗"), (left, 19, "└╚"), (right, 19, "┘╝")] {
        if !want.contains(cell(col, row)) {
            faults.push(format!("the box «{text}»: corner at column {col}, row {row} is «{}»", cell(col, row)));
        }
    }
    for row in 16..=18 {
        for col in [left, right] {
            if !"│║".contains(cell(col, row)) {
                faults.push(format!("the box «{text}»: edge at column {col}, row {row} is «{}»", cell(col, row)));
            }
        }
    }
    let inside: String = (16..=18).flat_map(|row| (left + 1..right).map(move |col| (col, row))).map(|(c, r)| cell(c, r)).filter(|c| *c != ' ').collect();
    let want: String = printable::glyphs(&text).chars().filter(|c| *c != ' ').collect();
    if inside != want {
        faults.push(format!("the box's text «{text}» is not whole inside its frame: «{inside}»"));
    }
    faults
}

pub fn phone_line(view: &View, m: &dyn Messages) -> String {
    let View::Phone { surname, number } = view else { panic!("{view:?} is no phone window") };
    let d: String = number.iter().map(|n| char::from(b'0' + n)).collect();
    let dash = m.text(app::ports::presenter::PHONE_DASH, &[]).unwrap();
    let dots = m.text(app::ports::presenter::PHONE_DOTS, &[]).unwrap();
    let line = format!("{}{dots}{}{dash}{}{dash}{}", m.text(*surname, &[]).unwrap(), &d[..3], &d[3..5], &d[5..]);
    line.chars().take(80).collect()
}

pub fn phone_right(view: &View, m: &dyn Messages) -> usize {
    phone_line(view, m).chars().count() + 27
}

pub fn phone_faults(screen: &Screen, view: &View, m: &dyn Messages) -> Vec<String> {
    let (line, right) = (phone_line(view, m), phone_right(view, m));
    if right > 80 {
        return vec![format!("the phone window «{line}» runs to column {right}")];
    }
    let mut faults = vec![];
    let cell = |col: usize, row: usize| row_chars(screen, row)[col - 1];
    for (col, row, want) in [(25, 13, "┌╔"), (right, 13, "┐╗"), (25, 23, "└╚"), (right, 23, "┘╝")] {
        if !want.contains(cell(col, row)) {
            faults.push(format!("the phone window «{line}»: corner at column {col}, row {row} is «{}»", cell(col, row)));
        }
    }
    for row in 14..=22 {
        for col in [25, right] {
            if !"│║".contains(cell(col, row)) {
                faults.push(format!("the phone window «{line}»: edge at column {col}, row {row} is «{}»", cell(col, row)));
            }
        }
    }
    let inside: String = (26..right).map(|c| cell(c, 14)).collect();
    if inside != printable::glyphs(&format!(" {line}")) {
        faults.push(format!("the phone window's line «{line}» is not whole on its row: «{inside}»"));
    }
    faults
}

pub fn ukrainian_faults(recording: &str, pages: &BTreeMap<usize, Page>, shown: &BTreeMap<usize, Shown>) -> Vec<String> {
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let mut faults = vec![];
    for dump in pages.keys() {
        let s = &shown[dump];
        let (ru, ukr) = (s.ru_under.as_ref().unwrap_or(&s.ru), s.uk_under.as_ref().unwrap_or(&s.uk));
        let phone = s.open_phone.as_ref().map(|v| phone_right(v, &RussianRows).max(phone_right(v, &uk)) + 2);
        let masked = |row: u8, text: String| -> String {
            match phone {
                Some(right) if (13..=24).contains(&row) => {
                    text.chars().enumerate().map(|(i, c)| if (25..=right).contains(&(i + 1)) { ' ' } else { c }).collect()
                }
                _ => text,
            }
        };
        for row in 1..=25u8 {
            let (a, b) = (frames(&masked(row, ru.row_text(row))), frames(&masked(row, ukr.row_text(row))));
            if a != b {
                faults.push(format!("{recording} dump {dump} row {row}: uk frames «{b}», ru «{a}»"));
            }
        }
        if let Some(view) = &s.open_box {
            faults.extend(box_faults(&s.uk, view, &uk).into_iter().map(|f| format!("{recording} dump {dump}: {f}")));
        }
        if let Some(view) = &s.open_phone {
            faults.extend(phone_faults(ukr, view, &uk).into_iter().map(|f| format!("{recording} dump {dump}: {f}")));
        }
    }
    faults
}
