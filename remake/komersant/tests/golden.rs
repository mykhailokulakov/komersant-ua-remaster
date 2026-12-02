//! Golden scenarios (docs/test-strategy.md § 2.5, DR-2 § 3): each stage replays the first keys of a recorded run through the
//! game loop the binary runs (`komersant::play`, KOM-272) and checks the `expect.tsv` rows of its key range.
#[allow(dead_code)]
mod support;

use adapter_random::OriginalRandom;
use app::bankruptcy::Ports;
use app::main_screen::{GameError, GameState, MonthEndOutcome, MonthEndStep};
use app::month_end::MonthEnd;
use app::quit::{quit, QuitEnd};
use app::ports::presenter::BANK_TITLE;
use app::ports::{command_key, Clock, CrtLine, Key, Line, MessageId, Panel, Param, Piece, PlayerInput, Presenter, RandomSource, ScoreLine, Timestamp, View, MONTH_NAMES, WEEKDAY_NAMES};
use komersant::MonthEndProbe;
use app::start_game::start_game;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Turns};
use domain::real48::Real48;
use domain::start::MAX_PLAYERS;
use std::cell::Cell;
use std::ops::RangeInclusive;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::rc::Rc;
use std::path::Path;
use support::replay::{ran_out, replay, Quiet, RecordingPresenter, ReplayClock, ReplayInput, START};
use support::run::{key, run_dir, Row, Run, Source};

const BANK_SEED: &str = "bank-seed-78563412-aligned";

pub struct Rig {
    pub input: ReplayInput,
    pub clock: ReplayClock,
    pub presenter: RecordingPresenter,
    /// Seeded where `0AB6:0C42` ran, after the intro's two key reads (docs/test-strategy.md § 3). `play` hands it to the game at
    /// that call and leaves an unused generator here.
    pub random: OriginalRandom,
    /// State values for `mem` rows: keys consumed, field, bytes in hex.
    pub memory: Vec<(usize, String, String)>,
    /// A line entry (`read_line`) is being typed: set when it starts, cleared when it returns.
    pub line_open: Cell<bool>,
    /// Each line entry as it returned, with the keys read by then.
    pub entered: Vec<(usize, String)>,
}
impl Rig {
    pub fn note(&mut self, field: &str, bytes: &[u8]) {
        let hex = bytes.iter().map(|b| format!("{b:02x}")).collect();
        self.memory.push((self.input.consumed(), field.to_string(), hex));
    }
}

#[derive(Clone, Copy)]
enum Rows {
    /// Rows read off a screen, checked against the view models.
    Views,
    /// `mem` rows, checked against the values the stage notes.
    Memory,
}

/// Replays the first `last` keys of `run` through `play`. The stage ends when the game asks for one key more, or when
/// `play` returns with every key read; anything else fails the test.
fn play_keys(run: &Run, last: usize, play: impl FnOnce(&mut Rig)) -> Rig {
    let (input, clock, presenter) = replay(run.keys[..last].to_vec());
    let mut rig = Rig { input, clock, presenter, random: OriginalRandom::new(run.seed), memory: vec![], line_open: Cell::new(false), entered: vec![] };
    match catch_unwind(AssertUnwindSafe(|| play(&mut rig))) {
        Ok(()) => assert_eq!(rig.input.consumed(), last, "the game ended with {} of {last} keys read", rig.input.consumed()),
        Err(p) if p.downcast_ref::<String>() == Some(&ran_out(last)) => {}
        Err(p) => resume_unwind(p),
    }
    rig
}

fn stage(name: &str, keys: RangeInclusive<usize>, rows: Rows, play: impl FnOnce(&mut Rig)) {
    stage_with(name, keys, rows, &[], play)
}

/// `stage`, with the text rows of the ids in `lookups` also checked by their `LOOKUPS` entry (KOM-186). Each id must be in
/// `LOOKUPS`, and each must decide a row of the stage, so that a stale entry fails.
fn stage_with(name: &str, keys: RangeInclusive<usize>, rows: Rows, lookups: &[&str], play: impl FnOnce(&mut Rig)) {
    let run = Run::load(name).unwrap();
    let rig = play_keys(&run, *keys.end(), play);
    let mine = |r: &&Row| {
        keys.contains(&r.keys) && matches!((rows, &r.source), (Rows::Views, Source::Screen { .. }) | (Rows::Memory, Source::Memory { .. }))
    };
    let mine: Vec<&Row> = run.rows.iter().filter(mine).collect();
    assert!(!mine.is_empty(), "{name} {keys:?}: no rows to check");
    let lookup = |id: &str| LOOKUPS.iter().find(|(l, _)| *l == id).map(|(_, how)| *how);
    for id in lookups {
        assert!(lookup(id).is_some(), "{name}: {id} is not in LOOKUPS");
    }
    let (mut used, mut failed) = (vec![], vec![]);
    for r in &mine {
        let how = lookups.contains(&r.field.as_str()).then(|| lookup(&r.field)).flatten();
        let result = match (check(&rig, r), how) {
            (Ok(()), Some(how @ (Lookup::Digits | Lookup::Amount))) => {
                used.push(r.field.as_str());
                shows_digits(&rig, r, how)
            }
            (Err(_), Some(Lookup::Kept)) => {
                used.push(r.field.as_str());
                kept(&rig, r)
            }
            (Err(_), Some(Lookup::Panel)) => {
                used.push(r.field.as_str());
                panel_line(&rig, r)
            }
            (Err(_), Some(how @ (Lookup::Typed | Lookup::Entered(_) | Lookup::Line(_)))) => {
                used.push(r.field.as_str());
                prompt_line(&run, r, how)
            }
            (result, _) => result,
        };
        failed.extend(result.err());
    }
    for id in lookups {
        assert!(used.contains(id), "{name} {keys:?}: no row needs the lookup of {id}");
    }
    assert!(failed.is_empty(), "{name} {keys:?}: {} of {} rows fail:\n{}", failed.len(), mine.len(), failed.join("\n"));
}

/// How a text row of `LOOKUPS` is checked beyond its id being shown at its key (KOM-186).
#[derive(Clone, Copy)]
enum Lookup {
    /// A typed amount, whose row holds the text after the prompt's colon (KOM-184): at the row's key the prompt is the latest
    /// view and its entry is open, with the row's text typed so far.
    Typed,
    /// A prompt whose line goes on with these ids, each drawn as a view of its own: the roulette's bet kind and answer
    /// (`casino.md` C11). At the row's key a view of the line is drawn, or its number entry is open, and the prompt, the line's
    /// views after it and the text typed so far are the row's value.
    Line(&'static [&'static str]),
    /// An amount in a box: the view drawn at the row's key with the id shows the row's digits.
    Digits,
    /// A number in a line of a box or the secretary's report (KOM-255): the view drawn at the row's key with the id has a
    /// parameter whose digits are one of the row's runs of digits.
    Amount,
    /// A line the original draws once and keeps, the frame's credits and title (`intro-credits.md` rule 7, KOM-255): a view
    /// with the id was drawn at or before the row's key, as `latest_panel` keeps the panel.
    Kept,
    /// `Typed`, and after the entry's Enter the prompt stays with the accepted line while only views of these ids follow
    /// (KOM-255: the bank's amount under the term prompt, `bank.md` rules 6 and 8).
    Entered(&'static [&'static str]),
    /// A panel line still on screen under a window (KOM-256): the latest panel drawn at or before the row's key has the id's
    /// line, and the row's digits begin that line's digits (a line half covered by the window shows fewer, or none).
    Panel,
}

/// The closed list of text rows that need more than their id (KOM-186, coordinator's decision on review round 1).
const LOOKUPS: &[(&str, Lookup)] = &[
    ("str_0000_1f2d", Lookup::Typed), // the bank's amount, «Сумма»
    ("str_0000_1d2d", Lookup::Typed), // the bank's term
    ("str_0db6_2175", Lookup::Typed), // the race's bet
    ("str_0db6_2d74", Lookup::Typed), // «Ваша Ставка:», the slot's and the roulette's bet
    // «Вы ставите на »: « цвет - », « F2 - », «Красный», «Черный», « Чет», « Нечет», «Число:      »
    ("str_0db6_33e5", Lookup::Line(&["str_0db6_3414", "str_0db6_344c", "str_0db6_343d", "str_0db6_3445", "str_0db6_3453", "str_0db6_3458", "str_0db6_345f"])),
    ("str_05d0_1924", Lookup::Digits), // the ransom, «Если хочешь увидеть ее живой, гони » + the amount (M8)
    // KOM-255 (ST9)
    ("str_0ab6_0c4b", Lookup::Kept), // the frame's «Rada Ltd.»
    ("str_0ab6_0c55", Lookup::Kept), // the frame's «1991»
    ("str_0000_1a55", Lookup::Kept), // the main window's title «Коммерсантъ»
    ("str_0000_32cf", Lookup::Typed), // the exchange's «Сколько акров:»
    ("str_0000_3374", Lookup::Typed), // the exchange's «Сколько баррелей:»
    ("str_0000_4295", Lookup::Typed), // the sale's «Сколько акров:»
    ("str_0000_4358", Lookup::Typed), // the sale's «Сколько баррелей:»
    ("str_0000_1efe", Lookup::Entered(&["str_0000_1d2d"])), // the credit's amount, then the term prompt
    ("str_0000_2916", Lookup::Amount), // the car's insurance premium (`market.md` rule 8)
    ("str_0000_5182", Lookup::Amount), // the report's due day, «Вы должны вернуть деньги » + the day (`turn-calendar.md` rule 28)
    // KOM-256 (ST10)
    ("str_0000_116b", Lookup::Panel), // «Плата за дом :»
    ("str_0000_117a", Lookup::Panel), // «Плата за землю :»
    ("str_0000_118b", Lookup::Panel), // «Процент под кредит:»
    ("str_0000_119f", Lookup::Panel), // «Процент под долг  :»
    ("str_0000_11b3", Lookup::Panel), // «Подоходный налог:»
    ("str_0000_11c5", Lookup::Panel), // «BC:»
    ("str_0000_4183", Lookup::Amount), // the property screen's house and its value, the shared `house_value` (`market.md` F-3)
    ("str_0000_419e", Lookup::Amount), // the property screen's car and its value, the shared `car_value` (`market.md` F-3)
];

/// `Lookup::Typed` and `Lookup::Line` at the row's own key, replayed to it.
fn prompt_line(run: &Run, row: &Row, how: Lookup) -> Result<(), String> {
    let mut rig = play_keys(run, row.keys, play);
    let typed = if rig.line_open.get() { Some(rig.input.input_line().line()) } else { None };
    let views = &rig.presenter.views;
    let fail = |why: &str| Err(format!("{row:?}: {why} after {} keys", row.keys));
    let Some(at) = views.iter().rposition(|(_, v)| v.ids().iter().any(|i| i.0 == row.field)) else {
        return fail("the prompt was not shown");
    };
    let after = &views[at + 1..];
    match how {
        Lookup::Typed if !after.is_empty() => fail("the prompt is not the latest view"),
        Lookup::Typed | Lookup::Entered(_) if after.is_empty() && typed.as_deref() != Some(row.value.as_str()) => fail(&format!("the entry holds {typed:?}")),
        Lookup::Entered(follow) if !after.is_empty() => {
            if after.iter().any(|(_, v)| { let vi = v.ids(); vi.is_empty() || vi.iter().any(|i| !follow.contains(&i.0)) }) {
                return fail("a view other than the listed ones was drawn after the prompt");
            }
            let shown_at = views[at].0;
            match rig.entered.iter().find(|(k, _)| *k > shown_at) {
                Some((_, line)) if *line == row.value => Ok(()),
                line => fail(&format!("the accepted line is {line:?}")),
            }
        }
        Lookup::Line(ids) => {
            let on_line = |v: &View| { let vi = v.ids(); !vi.is_empty() && vi.iter().all(|i| ids.contains(&i.0)) };
            // views before the row's key must be the line's; at the key, a view drawn after the line's (the bet prompt on the
            // next line, key 52) is not on it
            if after.iter().any(|(k, v)| *k < row.keys && !on_line(v)) {
                return fail("a view off the line was drawn after the prompt");
            }
            let drawn_now = after.iter().any(|(k, v)| *k == row.keys && on_line(v));
            if !drawn_now && typed.is_none() {
                return fail("nothing of the line was drawn and no entry is open");
            }
            let shown = after.iter().filter(|(_, v)| on_line(v)).flat_map(|(_, v)| v.ids()).map(|i| russian(i.0));
            let line: String = [russian(&row.field)].into_iter().chain(shown).chain(typed).collect();
            let collapse = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
            if collapse(&line) != collapse(&row.value) { fail(&format!("the line reads {line:?}")) } else { Ok(()) }
        }
        _ => Ok(()),
    }
}

/// `Lookup::Digits`: a view drawn at the row's key with the id has a parameter whose digits are the row's. `Lookup::Amount`:
/// whose digits are one of the row's runs of digits.
fn shows_digits(rig: &Rig, row: &Row, how: Lookup) -> Result<(), String> {
    let digits = |t: &str| t.chars().filter(char::is_ascii_digit).collect::<String>();
    let text = |p: &Param| match p {
        Param::Text(t) => t.clone(),
        Param::Int(i) => i.to_string(),
        Param::Money(m) => m.number().to_string(),
    };
    let shown = rig.presenter.views_after(row.keys).flat_map(|v| match v {
        View::MessageBox { title, text: body } => [title, body].into_iter().flat_map(|l| l.0.iter()).collect::<Vec<_>>(),
        View::Secretary { reminders, .. } => reminders.iter().flat_map(|l| l.0.iter()).collect(),
        _ => vec![],
    });
    let mut params: Vec<String> = shown.filter_map(|p| match p { Piece::Msg(id, ps) if id.0 == row.field => Some(ps.iter().map(text).collect()), _ => None }).collect();
    // the property screen's house and car lines carry their value as a parameter of the view (KOM-256)
    params.extend(rig.presenter.views_after(row.keys).filter_map(|v| match (v, row.field.as_str()) {
        (View::Property { house: Some((_, value)), .. }, "str_0000_4183") | (View::Property { car: Some((_, value)), .. }, "str_0000_419e") => Some(text(value)),
        _ => None,
    }));
    let runs: Vec<&str> = row.value.split(|c: char| !c.is_ascii_digit()).filter(|r| !r.is_empty()).collect();
    let matches = |p: &String| match how {
        Lookup::Amount => runs.contains(&digits(p).as_str()),
        _ => digits(p) == digits(&row.value),
    };
    if params.iter().any(matches) { Ok(()) } else { Err(format!("{row:?}: the box shows {params:?}")) }
}

/// `Lookup::Panel`: the latest panel at or before the row's key has the id's line, whose digits begin with the row's.
fn panel_line(rig: &Rig, row: &Row) -> Result<(), String> {
    let digits = |t: &str| t.chars().filter(char::is_ascii_digit).collect::<String>();
    let line = latest_panel(rig, row.keys).and_then(|p| p.stats.iter().find(|l| l.ids().next().map(|i| i.0) == Some(row.field.as_str())));
    let shown = line.map(|l| l.0.iter().flat_map(|piece| match piece {
        Piece::Msg(_, ps) => ps.iter().map(|p| match p { Param::Text(t) => digits(t), Param::Int(i) => i.to_string(), Param::Money(m) => digits(&m.number()) }).collect(),
        _ => vec![],
    }).collect::<String>());
    match shown {
        Some(d) if d.starts_with(&digits(&row.value)) => Ok(()),
        _ => Err(format!("{row:?}: the latest panel shows {shown:?}")),
    }
}

/// `Lookup::Kept`: a view with the id was drawn at or before the row's key.
fn kept(rig: &Rig, row: &Row) -> Result<(), String> {
    let drawn = rig.presenter.views.iter().any(|(k, v)| *k <= row.keys && v.ids().iter().any(|i| i.0 == row.field));
    if drawn { Ok(()) } else { Err(format!("{row:?}: not drawn by {} keys", row.keys)) }
}

fn check(rig: &Rig, row: &Row) -> Result<(), String> {
    let found = match &row.source {
        Source::Memory { .. } => rig.memory.iter().any(|(k, f, v)| *k == row.keys && *f == row.field && *v == row.value),
        Source::Screen { .. } if is_catalogue_id(&row.field) => rig.presenter.views_after(row.keys).any(|v| v.ids().iter().any(|i| i.0 == row.field)),
        Source::Screen { .. } if row.field == "name" => rig.presenter.views_after(row.keys).any(|v| is_name_entry(v, &row.value)),
        Source::Screen { .. } if row.field == "bank" => visit_title(rig, row.keys).is_some() && russian(BANK_TITLE.0) == row.value,
        Source::Screen { line, .. } if row.field.starts_with("row ") => match score_cell(latest_score_rows(rig, row.keys), *line, &row.field["row ".len()..]) {
            Some(shown) => shown.contains(&row.value),
            None => return Err(format!("{row:?}: no lookup for field `{}` yet", row.field)),
        },
        Source::Screen { .. } => match panel_text(latest_panel(rig, row.keys), &row.field) {
            Some(shown) => shown.contains(&row.value),
            None => return Err(format!("{row:?}: no lookup for field `{}` yet", row.field)),
        },
    };
    found.then_some(()).ok_or_else(|| format!("{row:?}: not shown after {} keys", row.keys))
}

/// The latest panel drawn at or before `keys` keys: a box drawn later covers only part of the main screen, so the panel stays
/// visible under it (KOM-109 Q2). None when no panel was drawn by then.
fn latest_panel(rig: &Rig, keys: usize) -> Option<&Panel> {
    rig.presenter.views.iter().filter(|(k, _)| *k <= keys).filter_map(|(_, v)| if let View::Panel(p) = v { Some(p) } else { None }).last()
}

/// The rows of the latest score table drawn at or before `keys` keys (`View::HighScores`, `high-scores.md` rule 17).
fn latest_score_rows(rig: &Rig, keys: usize) -> Option<&[ScoreLine]> {
    rig.presenter.views.iter().filter(|(k, _)| *k <= keys).filter_map(|(_, v)| if let View::HighScores { rows, .. } = v { Some(rows.as_slice()) } else { None }).last()
}

/// The cell `column` of the score row on screen line `line` as `rows` show it, without the blanks of its width: lines 3 to 5 are
/// the title, the header and the underline, so line 6 is the first row. No value when no table or no such row was drawn, `None`
/// for a column without a lookup.
fn score_cell(rows: Option<&[ScoreLine]>, line: usize, column: &str) -> Option<Vec<String>> {
    let cell: fn(&ScoreLine) -> String = match column {
        "name" => |r| r.name.clone(),
        "grobl" => |r| r.grobl.number().trim().to_string(),
        "time" => |r| r.time.clone(),
        "score" => |r| r.score.to_string(),
        _ => return None,
    };
    Some(rows.and_then(|rows| rows.get(line.checked_sub(6)?)).map(cell).into_iter().collect())
}

/// The bank title of the visit open at `keys` keys: the window stays under the boxes drawn over it, as the panel does, but only
/// the title drawn right after the latest F1 read at or before `keys` counts, so a title from an earlier visit never does.
fn visit_title(rig: &Rig, keys: usize) -> Option<&View> {
    let f1 = rig.input.script()[..keys].iter().rposition(|k| *k == Key::F(1))? + 1;
    rig.presenter.views.iter().find(|(k, v)| *k == f1 && matches!(v, View::BankTable { .. })).map(|(_, v)| v)
}

/// The name window «Имя [10 букв] :» with the line typed so far (`spec/intro-credits.md` rule 11).
fn is_name_entry(v: &View, line: &str) -> bool {
    *v == View::Text(Line::of(NAME_ENTRY, vec![Param::Text(line.to_string())]))
}
const NAME_ENTRY: MessageId = MessageId("str_0ab6_1bf5");

/// A text row names its catalogue id (docs/test-strategy.md § 2.4); its value is the original's Russian text.
fn is_catalogue_id(field: &str) -> bool {
    ["str_", "ds_", "rtl_", "img_"].iter().any(|p| field.starts_with(p))
}

/// The panel field `field` (`app::main_screen::panel`, turn-calendar rule 8 and bank rule 21) as `panel` shows it, without the
/// blanks of its width: no value when no panel was drawn, `None` for a field the panel does not have. The date and weekday names
/// are the catalogue's Russian text, as the recording shows them.
fn panel_text(panel: Option<&Panel>, field: &str) -> Option<Vec<String>> {
    let text = |p: &Param| match p {
        Param::Text(t) => t.trim().to_string(),
        Param::Int(i) => i.to_string(),
        Param::Money(m) => m.number().trim().to_string(),
    };
    let stat = |id: &'static str| -> Option<String> {
        let line = panel?.stats.iter().find(|l| l.ids().next() == Some(MessageId(id)))?;
        match line.0.as_slice() {
            [app::ports::Piece::Msg(_, params)] => params.first().map(text),
            _ => None,
        }
    };
    let id = match field {
        "account" => "str_0000_1106",
        "you owe" => "str_0000_1116",
        "owed to you" => "str_0000_1126",
        "profit" => "str_0000_1136",
        "house_fee_rate" => "str_0000_116b",
        "land_fee_rate" => "str_0000_117a",
        "credit_rate_percent" => "str_0000_118b",
        "lent_rate_percent" => "str_0000_119f",
        "income_tax_rate" => "str_0000_11b3",
        "BC" => "str_0000_11c5",
        "weekday" => return Some(panel.map(|p| russian(WEEKDAY_NAMES[usize::from(p.weekday) - 1].0).trim().to_string()).into_iter().collect()),
        "date" => {
            let date = |p: &Panel| format!("{}-{}-{}", p.day, russian(MONTH_NAMES[usize::from(p.month) - 1].0), p.year);
            return Some(panel.map(date).into_iter().collect());
        }
        _ => return None,
    };
    Some(stat(id).into_iter().collect())
}

/// The Russian column of a catalogue row (`spec/catalogue/part*.tsv`), unescaped as `MessagesUk` reads its cells.
fn russian(id: &str) -> String {
    russian_row(id).unwrap_or_else(|| panic!("catalogue has no row {id}"))
}

fn russian_row(id: &str) -> Option<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/catalogue");
    let mut parts: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    parts.sort();
    let cell = parts
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "tsv"))
        .flat_map(|p| std::fs::read_to_string(p).unwrap().lines().map(String::from).collect::<Vec<_>>())
        .find_map(|l| l.strip_prefix(&format!("{id}\t")).map(|rest| rest.split('\t').nth(1).unwrap().to_string()))?;
    Some(unescape(&cell).unwrap_or_else(|e| panic!("{id}: {e}")))
}

/// The catalogue's cell escapes as `adapter-messages` reads them: `\\ \t \n \r \xHH` (two hex digits); any other escape is an
/// error, as it makes `MessagesUk::new` refuse the catalogue.
fn unescape(cell: &str) -> Result<String, String> {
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

// ---- Stages (DR-2 § 3, B6; the memory stage is the coordinator's answer Q2 on KOM-98) ----

/// Golden's `Screen`: it draws nothing, and refuses an R36 alias at each key of the main loop (QUAL 4), which `play` has in hand
/// when it saves the main screen (0000:5B54), the key the tick just read.
struct MainLoopKeys {
    script: Vec<Key>,
    keys: Rc<Cell<usize>>,
}
impl komersant::Screen for MainLoopKeys {
    fn set_transition_mode(&self, _: u8) {}
    fn set_pause_random(&self, _: Box<dyn app::ports::RandomSource>) {}
    fn save_main(&self) {
        let at = self.keys.get();
        no_alias(self.script[at - 1], at);
    }
    fn restore_main(&self) {}
}

fn is_box_with(v: &View, id: &str) -> bool {
    matches!(v, View::MessageBox { text, .. } if matches!(text.0.first(), Some(Piece::Msg(m, _)) if m.0 == id))
}

/// QUAL 4 (PR-151): at a read where R36 gives ⌫ a meaning the original does not (⌫ is Del), a recording of the original
/// would part from the remake without a failing row, so the replay refuses such a script.
fn no_backspace(script: &[Key], at: usize, read: &str) {
    assert_ne!(script.get(at), Some(&Key::Backspace), "replay: key {} is ⌫ at {read}, which R36 reads as Del", at + 1);
}

/// QUAL 4: the same for the main loop, where a digit or ⌫ is a command in the remake (R36) and ignored by the original.
fn no_alias(key: Key, at: usize) {
    assert_eq!(command_key(key), key, "replay: key {at} is {key:?} at the main loop, which R36 reads as {:?}", command_key(key));
}

/// The replay input, noting `oil_price_bc[1] = 0` before each read: before `InitRandomGameData` there is no start state, and DS above
/// 1D10h is 0 at start (`re/DECOMPILING.md`). Everything else is the replay's. `play` keeps only the notes made before the main
/// screen, where `InitRandomGameData` has run.
struct ZeroBcInput<'a> {
    input: &'a mut ReplayInput,
    memory: &'a mut Vec<(usize, String, String)>,
    line_open: &'a Cell<bool>,
    entered: &'a mut Vec<(usize, String)>,
}
impl PlayerInput for ZeroBcInput<'_> {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        self.memory.push((self.input.consumed(), BC_FIELD.into(), "000000000000".into()));
        self.input.next_key(wait_ms)
    }
    fn read_line(&mut self, max: usize) -> String {
        self.line_open.set(true);
        let line = self.input.read_line(max);
        self.line_open.set(false);
        self.entered.push((self.input.consumed(), line.clone()));
        line
    }
    fn flush(&mut self) {
        self.input.flush()
    }
    fn key_pressed(&mut self) -> bool {
        self.input.key_pressed()
    }
    fn input_line(&mut self) -> &mut CrtLine {
        self.input.input_line()
    }
}

const BC_FIELD: &str = "oil_price_bc[1]";

fn hex(bytes: [u8; 6]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The real month end, with `oil_price_bc[1]` noted when it starts and when it ends.
struct NotedMonthEnd {
    keys: Rc<Cell<usize>>,
    notes: Vec<(usize, String, String)>,
}
impl MonthEndProbe for NotedMonthEnd {
    fn run(&mut self, month_end: &mut MonthEnd, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        self.notes.push((self.keys.get(), BC_FIELD.into(), hex(g.start.players[0].rating.to_bytes())));
        let outcome = month_end.run(g, p)?;
        self.notes.push((self.keys.get(), BC_FIELD.into(), hex(g.start.players[0].rating.to_bytes())));
        Ok(outcome)
    }
}

/// The game as it ships (`komersant::play`, MAIN 0000:5ABA) on the rig, through the one replay rig (`support::play::play_on`, the
/// score files of `original/`), until the keys run out or the game ends; then the replay's guards and the state notes.
fn play(rig: &mut Rig) {
    let (script, keys) = (rig.input.script().to_vec(), rig.input.counter());
    let mut month_end = NotedMonthEnd { keys: keys.clone(), notes: vec![] };
    // `Randomize` (0AB6:0C42) runs once, right after the intro's last key read; the rig's generator is seeded for it
    let (mut seeded, intro_end) = (Some(std::mem::replace(&mut rig.random, OriginalRandom::new(0))), Cell::new(None));
    let mut random = |_| {
        intro_end.set(Some(keys.get()));
        Box::new(seeded.take().expect("one Randomize")) as Box<dyn RandomSource>
    };
    let screen = MainLoopKeys { script: script.clone(), keys: keys.clone() };
    let mut state = None;
    let mut input = ZeroBcInput { input: &mut rig.input, memory: &mut rig.memory, line_open: &rig.line_open, entered: &mut rig.entered };
    let ports = support::play::Ports { presenter: &mut rig.presenter, input: &mut input, clock: &mut rig.clock, screen: &screen,
        month_end_probe: Some(&mut month_end), random: &mut random };
    let result = support::play::play_on(ports, &mut state);
    if let Some(at) = intro_end.get() {
        no_backspace(&script, at - 1, "the intro end");
    }
    let welcome = rig.presenter.views.iter().find(|(_, v)| is_box_with(v, "str_0ab6_1b59")).map(|(k, _)| *k);
    if let Some(at) = welcome.filter(|at| *at < keys.get()) {
        no_backspace(&script, at, "the welcome box");
    }
    if let Some(main) = rig.presenter.views.iter().find(|(_, v)| *v == View::MainScreen).map(|(k, _)| *k) {
        rig.memory.retain(|(k, _, _)| *k < main); // orig: 0000:5B33, after InitRandomGameData
    }
    rig.memory.append(&mut month_end.notes);
    if let Some(g) = &state {
        note_state(rig, g);
    }
    if let Err(p) = result {
        resume_unwind(p);
    }
}

/// The six memdumps of the feed recordings (ST5, ST6) as `GameState` holds them when the replay ends. A feed run's replay ends at the
/// read of key K + 1, the stop where the stand takes dump K (build-process § Key feed), so these are dump K's bytes.
fn note_state(rig: &mut Rig, g: &GameState) {
    let pl = &g.start.players[0];
    for (field, value) in [("player_money[1]", pl.money), (BC_FIELD, pl.rating), ("player_oil[1]", pl.oil), ("player_land[1]", pl.land)] {
        rig.note(field, &value.to_bytes());
    }
    rig.note("hospital_days_left[1]", &[g.calendar.hospital_days_left[0]]);
    rig.note("date", &date_bytes(&g.calendar));
    // the targeted recordings' own memdumps (ST7, ST8), at their `re/globals.tsv` widths
    let (e, m) = (&g.events, &g.events.mafia);
    for (field, value) in [("lent_total[1]", g.accounts[0].lent_total), ("oil_price_bc[0]", g.start.market.oil_price)] {
        rig.note(field, &value.to_bytes());
    }
    // the visits recording's own memdumps (ST9), at their `re/globals.tsv` widths
    let mk = &g.start.market;
    for (field, value) in [("car_value", mk.car_value), ("house_value", mk.house_value), ("land_price", mk.land_price)] {
        rig.note(field, &value.to_bytes());
    }
    rig.note("car_insured", &[u8::from(mk.car_insured)]);
    rig.note("exchange_closed_this_month", &[u8::from(g.exchange.closed)]);
    // DS:440C is `credit_due_day[2,1]`: DS:4402 + 10, month 2's word for player 1
    rig.note("credit_due_day[2,1]", &g.accounts[0].credit_due_day[1].to_le_bytes());
    for (field, value) in [("oil_offer_barrels[1]", e.oil_offer_barrels[0]), ("oil_offer_price", e.oil_offer_price), ("oil_deal_cost", e.oil_deal_cost)] {
        rig.note(field, &value.to_bytes());
    }
    rig.note("play_time_origin", &g.calendar.play_time_origin.to_le_bytes());
    // the two-player recording's own memdumps (ST10), at their `re/globals.tsv` widths
    let p2 = &g.start.players[1];
    for (field, value) in [("player_money[2]", p2.money), ("oil_price_bc[2]", p2.rating), ("player_oil[2]", p2.oil), ("player_land[2]", p2.land)] {
        rig.note(field, &value.to_bytes());
    }
    let t = &g.turns;
    let bytes = [
        ("hospital_days_left[2]", g.calendar.hospital_days_left[1]),
        ("player_car[2]", p2.car),
        ("house_rooms[2]", p2.house_rooms),
        ("current_player", t.current),
        ("player_out[1]", u8::from(t.out[0])),
        ("player_out[2]", u8::from(t.out[1])),
        ("year_number", g.calendar.year_number),
        ("round_wrapped", u8::from(t.round_wrapped)),
    ];
    for (field, value) in bytes {
        rig.note(field, &[value]);
    }
    rig.note("year", &g.calendar.date.year.to_le_bytes());
    for (field, value) in [("player_car[1]", pl.car), ("house_rooms[1]", pl.house_rooms), ("mafia_share_percent[1]", pl.mafia_share_percent)] {
        rig.note(field, &[value]);
    }
    let flags = [
        ("ransom_refused[1]", m.ransom_refused[0]),
        ("wife_lost[1]", m.wife_lost[0]),
        ("mafia_extorting[1]", m.extorting[0]),
        ("detective_hired[1]", m.detective_hired[0]),
        ("stolen_oil_flag[1]", e.stolen_oil_flag[0]),
        ("court_case_pending[1]", e.court_case_pending[0]),
    ];
    for (field, value) in flags {
        rig.note(field, &[u8::from(value)]);
    }
    for (field, value) in [("stolen_oil_timer[1]", e.stolen_oil_timer[0]), ("court_timer[1]", e.court_timer[0])] {
        rig.note(field, &value.to_le_bytes());
    }
}

/// DS:03A2-03A9: weekday, year_number, then day_of_month, month and year as little-endian words (`re/globals.tsv`).
fn date_bytes(c: &Calendar) -> Vec<u8> {
    let d = c.date;
    [vec![c.weekday, c.year_number], [d.day_of_month, d.month, d.year].iter().flat_map(|w| w.to_le_bytes()).collect()].concat()
}

/// The memdump addresses the remake keeps no cell for, each with its reason; a stage may skip only these.
const NO_CELL: &[(&str, &str)] = &[
    // `amount`, a scratch Real48 that nine units use for their own locals (`re/globals.tsv`); the remake keeps those in locals
    ("DS:448C", "the remake keeps the typed amount in a local, not a global cell"),
];

/// The `mem` rows of `keys`, each against the state noted last at its key count, one replay per key count. A row in `known` must
/// fail, so that the fix which makes it pass also removes its mark. The rows of an address in `no_cell` are skipped; each must be
/// listed in `NO_CELL` and name a row of the stage (KOM-186).
fn memory_stage(name: &str, keys: RangeInclusive<usize>, known: &[(usize, &str)], no_cell: &[&str]) {
    let run = Run::load(name).unwrap();
    let memory = |r: &&Row| keys.contains(&r.keys) && matches!(r.source, Source::Memory { .. });
    let addr = |r: &Row| match &r.source {
        Source::Memory { addr } => addr.clone(),
        Source::Screen { .. } => unreachable!("a mem row"),
    };
    for a in no_cell {
        assert!(NO_CELL.iter().any(|(listed, _)| listed == a), "{name}: {a} is not in NO_CELL");
        assert!(run.rows.iter().filter(memory).any(|r| addr(r) == *a), "{name} {keys:?}: no row of {a}, which is skipped");
    }
    let rows: Vec<&Row> = run.rows.iter().filter(memory).filter(|r| !no_cell.contains(&addr(r).as_str())).collect();
    assert!(!rows.is_empty(), "{name} {keys:?}: no rows to check");
    let known: Vec<(usize, &str)> = known.iter().copied().filter(|(k, _)| keys.contains(k)).collect();
    for mark in &known {
        assert!(rows.iter().any(|r| (r.keys, r.field.as_str()) == *mark), "{name}: known failure {mark:?} names no row");
    }
    let mut counts: Vec<usize> = rows.iter().map(|r| r.keys).collect();
    counts.sort_unstable();
    counts.dedup();
    let mut failed = vec![];
    for k in counts {
        let rig = play_keys(&run, k, play);
        for r in rows.iter().filter(|r| r.keys == k) {
            let got = rig.memory.iter().rev().find(|(at, f, _)| *at == k && *f == r.field).map(|(_, _, v)| v.as_str());
            match (got == Some(r.value.as_str()), known.contains(&(k, r.field.as_str()))) {
                (true, true) => failed.push(format!("{r:?}: passes now; remove its KOM-257 mark")),
                (false, false) => failed.push(format!("{r:?}: the remake holds {got:?}")),
                _ => {}
            }
        }
    }
    assert!(failed.is_empty(), "{name} {keys:?}: {} of {} rows fail:\n{}", failed.len(), rows.len(), failed.join("\n"));
}

const WEEK: &str = "events-week-2c573412";
const YEAR: &str = "events-year-78563412";

// ---- GD1 stages (KOM-182): the first-week recording (ST5), and the year recording (ST6) up to 31-Dec-2000 ----

#[test]
fn week_birthday_visit() {
    stage(WEEK, 1..=52, Rows::Views, play);
}

#[test]
fn week_birthday_visit_memory() {
    memory_stage(WEEK, 1..=52, &[], &[]);
}

#[test]
fn year_first_event_day() {
    stage(YEAR, 1..=11, Rows::Views, play);
}

#[test]
fn year_first_event_day_memory() {
    memory_stage(YEAR, 1..=11, &[], &[]);
}

#[test]
fn year_first_charged_month_end() {
    stage(YEAR, 12..=173, Rows::Views, play);
}

#[test]
fn year_first_charged_month_end_memory() {
    memory_stage(YEAR, 12..=173, &[], &[]);
}

#[test]
fn year_to_1_jul_2000() {
    stage(YEAR, 174..=995, Rows::Views, play);
}

#[test]
fn year_to_1_jul_2000_memory() {
    memory_stage(YEAR, 174..=995, &[], &[]);
}

/// Every row whose screen still reads 31-Dec-2000, the year-end charts and «Анонимка» included. The score table, from key 1994,
/// is GD2's (coordinator Q2 and Q3 on KOM-182).
#[test]
fn year_to_31_dec_2000() {
    stage(YEAR, 996..=1993, Rows::Views, play);
}

#[test]
fn year_to_31_dec_2000_memory() {
    memory_stage(YEAR, 996..=1993, &[], &[]);
}

// ---- GD2 stage (KOM-183): the year recording (ST6) across the year end, from the score table to 2-Jan-2001 ----

/// The score table of 2000 with the player's row (`high-scores.md` rule 15), the key read in it and its rule box, then the main
/// screen on 1-Jan-2001 and 2-Jan-2001 (`turn-calendar.md` rule 16).
#[test]
fn year_end_into_2_jan_2001() {
    stage(YEAR, 1994..=1997, Rows::Views, play);
}

#[test]
fn year_end_into_2_jan_2001_memory() {
    memory_stage(YEAR, 1994..=1997, &[], &[]);
}

// ---- GD4 stages (KOM-255): the visits recording of ST9 (KOM-249), every row in the stages DR-4 names ----

const VISITS: &str = "visits-78563412";

/// The 1-Jan holiday box, the car of row 7 and its insurance (`market.md` rule 8), and the house it leaves unaffordable.
#[test]
fn visits_first_purchase_and_insurance() {
    stage_with(VISITS, 1..=31, Rows::Views, &["str_0ab6_0c4b", "str_0ab6_0c55", "str_0000_1a55", "str_0000_2916"], play);
}

#[test]
fn visits_first_purchase_and_insurance_memory() {
    memory_stage(VISITS, 1..=31, &[], &[]);
}

/// The exchange's Sunday box, then 10 acres and 10 barrels bought.
#[test]
fn visits_first_exchange_purchase() {
    stage_with(VISITS, 32..=42, Rows::Views, &["str_0000_32cf", "str_0000_3374"], play);
}

#[test]
fn visits_first_exchange_purchase_memory() {
    memory_stage(VISITS, 32..=42, &[], &[]);
}

/// F4: 5 acres and 5 barrels sold, then the car.
#[test]
fn visits_property_sales() {
    stage_with(VISITS, 43..=53, Rows::Views, &["str_0000_4295", "str_0000_4358"], play);
}

#[test]
fn visits_property_sales_memory() {
    memory_stage(VISITS, 43..=53, &[], &[]);
}

/// The no-car box, the G15 replacement of row 1 with its insurance refused, and a credit of 1000 for one month.
#[test]
fn visits_replacement_and_bank() {
    stage_with(VISITS, 54..=67, Rows::Views, &["str_0000_2916", "str_0000_1efe", "str_0000_1d2d"], play);
}

#[test]
fn visits_replacement_and_bank_memory() {
    memory_stage(VISITS, 54..=67, &[], &[]);
}

/// January's charged month end, with its tax box.
#[test]
fn visits_january_month_end() {
    stage(VISITS, 68..=206, Rows::Views, play);
}

#[test]
fn visits_january_month_end_memory() {
    memory_stage(VISITS, 68..=206, &[], &[]);
}

/// The secretary's report on 1-Feb, with the credit's due-day line.
#[test]
fn visits_secretary_report() {
    stage_with(VISITS, 207..=209, Rows::Views, &["str_0000_5182"], play);
}

#[test]
fn visits_secretary_report_memory() {
    memory_stage(VISITS, 207..=209, &[], &[]);
}

/// `A`, the copyright box, and the author box.
#[test]
fn visits_credits() {
    stage(VISITS, 210..=212, Rows::Views, play);
}

#[test]
fn visits_credits_memory() {
    memory_stage(VISITS, 210..=212, &[], &[]);
}

/// Esc, the quit, the 2000 table, the scoring-rule box and the advert, to its last screen.
#[test]
fn visits_end_at_the_advert() {
    stage(VISITS, 213..=217, Rows::Views, play);
}

#[test]
fn visits_end_at_the_advert_memory() {
    memory_stage(VISITS, 213..=217, &[], &[]);
}

// ---- GD5 stages (KOM-256): the two-player recording of ST10 (KOM-253), every row in the stages DR-4 names ----

const VISITS_TWO: &str = "visits-two-78563412";

/// The start with player 2 (`b`) current on 31-Dec-1999 (`turn-calendar.md` § Game start), his 1999 charts and the New Year box.
#[test]
fn two_start_with_player_2_current() {
    stage_with(VISITS_TWO, 1..=13, Rows::Views, &["str_0ab6_0c4b", "str_0ab6_0c55"], play);
}

#[test]
fn two_start_with_player_2_current_memory() {
    memory_stage(VISITS_TWO, 1..=13, &[], &[]);
}

/// The wrap to player 1 (rule 16.6, `round_wrapped`; the turn box inside `NextPlayer`, 0DB6:1577), the market rebuilt for him
/// in 2000, his car and its insurance, the exchange and the secretary.
#[test]
fn two_wrap_to_player_1() {
    stage_with(VISITS_TWO, 14..=34, Rows::Views, &["str_0000_11c5", "str_0000_2916", "str_0000_32cf"], play);
}

#[test]
fn two_wrap_to_player_1_memory() {
    memory_stage(VISITS_TWO, 14..=34, &[], &[]);
}

/// Player 1's quit and the hand-over to player 2 with its turn box (rule 19, no year step: the index goes up).
#[test]
fn two_quit_hand_over() {
    stage_with(VISITS_TWO, 35..=37, Rows::Views, &["str_0000_116b", "str_0000_117a", "str_0000_118b", "str_0000_119f", "str_0000_11b3", "str_0000_11c5"], play);
}

#[test]
fn two_quit_hand_over_memory() {
    memory_stage(VISITS_TWO, 35..=37, &[], &[]);
}

/// Player 2's visits on what player 1 left (`market.md` F-3): the same lists, `a`'s `car_value` as his trade-in, the shared
/// `car_insured` cleared, and `a`'s `house_value` on his property screen.
#[test]
fn two_player_2_on_the_inherited_values() {
    let panel = ["str_0000_117a", "str_0000_118b", "str_0000_119f", "str_0000_11b3", "str_0000_11c5"];
    let lookups = [&panel[..], &["str_0000_2916", "str_0000_4183", "str_0000_419e", "str_0000_4295"]].concat();
    stage_with(VISITS_TWO, 38..=44, Rows::Views, &lookups, play);
}

#[test]
fn two_player_2_on_the_inherited_values_memory() {
    memory_stage(VISITS_TWO, 38..=44, &[], &[]);
}

/// The last quit with every player out (rule 18.1), the 2000 table, the scoring-rule box and the advert's two screens.
#[test]
fn two_game_end() {
    stage(VISITS_TWO, 45..=50, Rows::Views, play);
}

#[test]
fn two_game_end_memory() {
    memory_stage(VISITS_TWO, 45..=50, &[], &[]);
}

// ---- GD3 stages (KOM-186): the targeted recordings of ST7 (KOM-184) and ST8 (KOM-185), every row of each ----

const AMOUNT: &str = "DS:448C";

/// Every row of a targeted recording, from its first key to its last.
fn whole(name: &str) -> RangeInclusive<usize> {
    1..=Run::load(name).unwrap().keys.len()
}

const RELATIVE: &str = "events-relative-d7563412";

/// E11, a relative dies: the inheritance (ST7).
#[test]
fn relative() {
    stage(RELATIVE, whole(RELATIVE), Rows::Views, play);
}

#[test]
fn relative_memory() {
    memory_stage(RELATIVE, whole(RELATIVE), &[], &[]);
}

const BANKFAIL: &str = "events-bankfail-99563412";

/// E13, the bank failure after lending on 3-Jan (ST7).
#[test]
fn bankfail() {
    stage_with(BANKFAIL, whole(BANKFAIL), Rows::Views, &["str_0000_1f2d", "str_0000_1d2d"], play);
}

#[test]
fn bankfail_memory() {
    memory_stage(BANKFAIL, whole(BANKFAIL), &[], &[]);
}

const DECREE: &str = "events-decree-6a573412";

/// E16, the banknote decree (ST7).
#[test]
fn decree() {
    stage(DECREE, whole(DECREE), Rows::Views, play);
}

#[test]
fn decree_memory() {
    memory_stage(DECREE, whole(DECREE), &[], &[]);
}

const OILSHOCK: &str = "events-oilshock-ea563412";

/// E17, the oil shock, with the restaurant stranger's oil (ST7).
#[test]
fn oilshock() {
    stage(OILSHOCK, whole(OILSHOCK), Rows::Views, play);
}

#[test]
fn oilshock_memory() {
    memory_stage(OILSHOCK, whole(OILSHOCK), &[], &[]);
}

const PARCEL: &str = "events-parcel-b25a3412";

/// E31, the parcel with a bomb, and `play_time_origin` (OQ1) (ST7).
#[test]
fn parcel() {
    stage(PARCEL, whole(PARCEL), Rows::Views, play);
}

#[test]
fn parcel_memory() {
    memory_stage(PARCEL, whole(PARCEL), &[], &[]);
}

const PHONE: &str = "events-phone-7f563412";

/// E32, the phone call with a deal (ST7).
#[test]
fn phone() {
    stage(PHONE, whole(PHONE), Rows::Views, play);
}

#[test]
fn phone_memory() {
    memory_stage(PHONE, whole(PHONE), &[], &[]);
}

const MAFIA: &str = "events-mafia-68703412";

/// The mafia, from a refused ransom to freedom (ST8).
#[test]
fn mafia() {
    stage_with(MAFIA, whole(MAFIA), Rows::Views, &["str_05d0_1924"], play);
}

#[test]
fn mafia_memory() {
    memory_stage(MAFIA, whole(MAFIA), &[], &[AMOUNT]);
}

const STRANGER: &str = "events-stranger-ea563412";

/// The stranger's stolen oil, through the police and the court to the verdict (ST8).
#[test]
fn stranger() {
    stage(STRANGER, whole(STRANGER), Rows::Views, play);
}

#[test]
fn stranger_memory() {
    memory_stage(STRANGER, whole(STRANGER), &[], &[]);
}

const RACE: &str = "events-race-19573412";

/// A race with a bet of 100 on lane 1, won (ST8).
#[test]
fn race() {
    stage_with(RACE, whole(RACE), Rows::Views, &["str_0db6_2175"], play);
}

#[test]
fn race_memory() {
    memory_stage(RACE, whole(RACE), &[], &[AMOUNT]);
}

const SLOT: &str = "events-slot-fe573412";

/// The slot machine, a bet of 10, won (ST8).
#[test]
fn slot() {
    stage_with(SLOT, whole(SLOT), Rows::Views, &["str_0db6_2d74"], play);
}

#[test]
fn slot_memory() {
    memory_stage(SLOT, whole(SLOT), &[], &[AMOUNT]);
}

const ROULETTE: &str = "events-roulette-eb563412";

/// The roulette: a colour, a parity and a number bet of 10 (ST8).
#[test]
fn roulette() {
    stage_with(ROULETTE, whole(ROULETTE), Rows::Views, &["str_0db6_2d74", "str_0db6_33e5"], play);
}

#[test]
fn roulette_memory() {
    memory_stage(ROULETTE, whole(ROULETTE), &[], &[AMOUNT]);
}

/// A score row is read from the screen line it was recorded on, and a column without a lookup is refused.
#[test]
fn a_score_row_is_its_screen_line() {
    let rows = [("roma", 291), ("a", 211)].map(|(name, score)| ScoreLine { name: name.into(), score, ..blank_score_line() });
    assert_eq!(score_cell(Some(&rows), 7, "name"), Some(vec!["a".to_string()]));
    assert_eq!(score_cell(Some(&rows), 6, "score"), Some(vec!["291".to_string()]));
    assert_eq!(score_cell(Some(&rows), 8, "name"), Some(vec![]), "no such row");
    assert_eq!(score_cell(Some(&rows), 5, "name"), Some(vec![]), "the underline");
    assert_eq!(score_cell(None, 6, "name"), Some(vec![]), "no table drawn");
    assert_eq!(score_cell(Some(&rows), 6, "date"), None, "no lookup");
}

fn blank_score_line() -> ScoreLine {
    let zero = domain::money::format_money(Real48::ZERO, false).unwrap();
    ScoreLine { name: String::new(), grobl: zero.clone(), land: zero.clone(), oil: zero, time: String::new(), date: String::new(), score: 0 }
}

/// PR-272 r1 QUAL 2: the zero `oil_price_bc[1]` notes of the start-up stop at the main screen, where `InitRandomGameData` has
/// set the value; the reads of the main loop and the year end after it note nothing.
#[test]
fn the_zero_bc_notes_end_at_the_main_screen() {
    let rig = play_keys(&Run::load(BANK_SEED).unwrap(), 11, play);
    let main = rig.presenter.views.iter().find(|(_, v)| *v == View::MainScreen).map(|(k, _)| *k).expect("the main screen");
    let zero: Vec<usize> = rig.memory.iter().filter(|(_, f, v)| f == BC_FIELD && v == "000000000000").map(|(k, _, _)| *k).collect();
    assert!(zero.contains(&(main - 1)), "the start-up's last read is noted: {zero:?}");
    assert!(zero.iter().all(|k| *k < main), "zero noted at or after the main screen (key {main}): {zero:?}");
}

#[test]
fn the_date_bytes_are_the_recorded_layout() {
    let mut c = Calendar::at_start();
    (c.weekday, c.year_number) = (6, 1);
    c.date = domain::calendar::Date { day_of_month: 1, month: 1, year: 2000 };
    let hex: String = date_bytes(&c).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "060101000100d007"); // ST6, dump 10, `date`, mem DS:03A2
}

#[test]
fn a_known_failure_that_names_no_row_fails() {
    let r = catch_unwind(|| memory_stage(YEAR, 1..=11, &[(11, "player_cash[1]")], &[]));
    assert!(r.unwrap_err().downcast_ref::<String>().unwrap().contains("names no row"));
}

#[test]
fn a_known_failure_that_passes_fails() {
    let r = catch_unwind(|| memory_stage(YEAR, 1..=11, &[(11, "date")], &[]));
    assert!(r.unwrap_err().downcast_ref::<String>().unwrap().contains("remove its KOM-257 mark"));
}

/// KOM-186: an address skipped with no row in the stage is a stale entry, and only a `NO_CELL` address may be skipped.
#[test]
fn a_skipped_address_with_no_row_fails() {
    let r = catch_unwind(|| memory_stage(YEAR, 1..=11, &[], &[AMOUNT]));
    assert!(r.unwrap_err().downcast_ref::<String>().unwrap().contains("no row of DS:448C, which is skipped"));
}

#[test]
fn only_a_no_cell_address_is_skipped() {
    let r = catch_unwind(|| memory_stage(SLOT, whole(SLOT), &[], &["DS:44F8"]));
    assert!(r.unwrap_err().downcast_ref::<String>().unwrap().contains("DS:44F8 is not in NO_CELL"));
}

/// KOM-186: a listed prompt row passes only with the remake's text at the row's own key: the bank's amount is 10000 after 25
/// keys but 1000 after 24, and the roulette's answer at key 52 is «Черный», not «Красный», and not yet drawn at key 51.
#[test]
fn a_prompt_line_is_checked_at_its_own_key() {
    let line = Lookup::Line(&["str_0db6_3414", "str_0db6_344c", "str_0db6_343d", "str_0db6_3445", "str_0db6_3453", "str_0db6_3458", "str_0db6_345f"]);
    for (name, keys, value, how) in [(BANKFAIL, 25, "10000", Lookup::Typed), (ROULETTE, 52, "Вы ставите на  цвет - Черный", line)] {
        let run = Run::load(name).unwrap();
        let row = run.rows.iter().find(|r| r.keys == keys && r.value == value).expect("the recorded row");
        assert_eq!(prompt_line(&run, row, how), Ok(()), "{name} {keys}");
        let wrong = Row { value: value.replace("10000", "10001").replace("Черный", "Красный"), ..row.clone() };
        assert!(prompt_line(&run, &wrong, how).is_err(), "{name} {keys}: {}", wrong.value);
        let early = Row { keys: keys - 1, ..row.clone() };
        assert!(prompt_line(&run, &early, how).is_err(), "{name}: the row one key early");
    }
}

/// KOM-186: a stage may name only a `LOOKUPS` id, and only one that decides a row.
#[test]
fn a_lookup_outside_the_list_fails() {
    let r = catch_unwind(|| stage_with(SLOT, whole(SLOT), Rows::Views, &["str_0db6_3312"], play));
    assert!(r.unwrap_err().downcast_ref::<String>().unwrap().contains("str_0db6_3312 is not in LOOKUPS"));
}

#[test]
fn a_lookup_no_row_needs_fails() {
    let r = catch_unwind(|| stage_with(SLOT, whole(SLOT), Rows::Views, &["str_0db6_2d74", "str_0db6_33e5"], play));
    assert!(r.unwrap_err().downcast_ref::<String>().unwrap().contains("no row needs the lookup of str_0db6_33e5"));
}

/// KOM-255: the visits recording's lookups pass the remake's values only. The premium 15698 and the due day 5 pass, 15699 and 6
/// do not; the frame's «Rada Ltd.» is kept from key 2, so it fails one key earlier; the credit's amount 1000 stays under the
/// term prompt at key 66, and 1001 fails there, as 1000 does after 64 keys.
#[test]
fn the_visits_lookups_check_their_values() {
    let run = Run::load(VISITS).unwrap();
    let row = |keys: usize, field: &str| run.rows.iter().find(|r| r.keys == keys && r.field == field).expect("the recorded row").clone();
    for (r, from, to) in [(row(20, "str_0000_2916"), "15698", "15699"), (row(208, "str_0000_5182"), " 5-", " 6-")] {
        let rig = play_keys(&run, r.keys, play);
        assert_eq!(shows_digits(&rig, &r, Lookup::Amount), Ok(()));
        let wrong = Row { value: r.value.replace(from, to), ..r.clone() };
        assert!(shows_digits(&rig, &wrong, Lookup::Amount).is_err(), "{}", wrong.value);
    }
    let frame = row(10, "str_0ab6_0c55");
    assert_eq!(kept(&play_keys(&run, 10, play), &frame), Ok(()));
    assert!(kept(&play_keys(&run, 1, play), &Row { keys: 1, ..frame }).is_err(), "not drawn before key 2");
    let amount = row(66, "str_0000_1efe");
    let entered = Lookup::Entered(&["str_0000_1d2d"]);
    assert_eq!(prompt_line(&run, &amount, entered), Ok(()));
    assert!(prompt_line(&run, &Row { value: "1001".into(), ..amount.clone() }, entered).is_err());
    assert!(prompt_line(&run, &Row { keys: 64, ..amount }, entered).is_err(), "100 is typed after 64 keys");
}

/// KOM-186: the ransom row's digits are the remake's: 1810 at key 88 passes and 1811 does not.
#[test]
fn the_ransom_box_shows_its_digits() {
    let run = Run::load(MAFIA).unwrap();
    let row = run.rows.iter().find(|r| r.field == "str_05d0_1924").expect("the ransom row");
    let rig = play_keys(&run, row.keys, play);
    assert_eq!(shows_digits(&rig, row, Lookup::Digits), Ok(()));
    let wrong = Row { value: row.value.replace("1810", "1811"), ..row.clone() };
    assert!(shows_digits(&rig, &wrong, Lookup::Digits).is_err());
}

#[test]
fn bank_seed_keys_1_to_7() {
    stage(BANK_SEED, 1..=7, Rows::Views, play);
}

#[test]
fn bank_seed_keys_8_to_10() {
    stage(BANK_SEED, 8..=10, Rows::Views, play);
}

#[test]
fn bank_seed_key_11() {
    stage(BANK_SEED, 11..=11, Rows::Views, play);
}

#[test]
fn bank_seed_memory() {
    stage(BANK_SEED, 1..=11, Rows::Memory, play);
}

#[test]
fn checklist_s01() {
    stage("checklist-s01", 1..=10, Rows::Views, play);
}

#[test]
fn checklist_s02() {
    stage("checklist-s02", 1..=14, Rows::Views, play);
}

#[test]
fn checklist_s03() {
    stage("checklist-s03", 1..=12, Rows::Views, play);
}

#[test]
fn checklist_s10() {
    stage("checklist-s10", 1..=11, Rows::Views, play);
}

// ---- The replay fake (KOM-98 test cases 1-4, R28) ----

fn at(second: u8, hundredths: u8) -> Timestamp {
    Timestamp { second, hundredths, ..START }
}

#[test]
fn after_the_two_intro_keys_now_is_12_00_00_74_on_1991_09_27() {
    let run = Run::load(BANK_SEED).unwrap();
    let (mut input, clock, _) = replay(run.keys);
    assert_eq!(clock.now(), START);
    assert_eq!((input.next_key(0), input.next_key(5000)), (Some(Key::Enter), Some(Key::Char('2'))));
    assert_eq!(clock.now(), Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 74 });
}

#[test]
fn every_key_of_a_line_entry_adds_37_hundredths() {
    let keys = [Key::Char('a'), Key::Char('b'), Key::Backspace, Key::Char('c'), Key::Enter];
    let (mut input, clock, _) = replay(keys.to_vec());
    assert_eq!(input.read_line(10), "ac");
    assert_eq!(clock.now(), at(1, 85)); // 5 keys: 185 hundredths
}

/// KOM-237 B1: a line entry is Crt's editor, as in the terminal adapter: Ctrl-A erases the line, an arrow is dropped.
#[test]
fn a_line_entry_follows_crts_ctrl_arms() {
    let keys = [Key::Char('a'), Key::Other(0x01), Key::Char('b'), Key::Other(0xC8), Key::Enter];
    let (mut input, _, _) = replay(keys.to_vec());
    assert_eq!(input.read_line(10), "b");
}

/// KOM-237: the replay keeps one `Input` buffer, as the terminal adapter does, so Ctrl-F in the second line re-types the
/// rest of the first.
#[test]
fn a_second_line_entry_re_types_the_first_with_ctrl_f() {
    let keys = [Key::Char('1'), Key::Char('2'), Key::Char('3'), Key::Enter, Key::Char('9'), Key::Other(0x06), Key::Enter];
    let (mut input, _, _) = replay(keys.to_vec());
    assert_eq!((input.read_line(126), input.read_line(126)), ("123".to_string(), "923".to_string()));
}

/// R28 (PR-237 round 1 B2): the replay script holds only `Key::Other` bytes the terminal adapter gives
/// (`adapter_terminal::keys::is_other_byte`): no printable code, no code with its own variant, none of 80h to 82h or 84h (R48).
#[test]
fn the_replay_refuses_an_other_byte_the_adapter_never_gives() {
    for b in [0x00, 0x03, 0x08, 0x0D, 0x1B, 0x41, 0x80, 0x84, 0xBB, 0xC7, 0xD3] {
        let r = std::panic::catch_unwind(|| replay(vec![Key::Other(b)]));
        let msg = *r.err().unwrap_or_else(|| panic!("{b:#04X} accepted")).downcast::<String>().unwrap();
        assert!(msg.contains("is not a byte the terminal adapter gives"), "{b:#04X}: {msg}");
    }
    let (mut input, _, _) = replay(vec![Key::Other(0x01), Key::Other(0xC8), Key::Other(0x83)]);
    assert_eq!((input.next_key(0), input.next_key(0), input.next_key(0)), (Some(Key::Other(0x01)), Some(Key::Other(0xC8)), Some(Key::Other(0x83))));
}

#[test]
fn sleep_does_not_move_now() {
    let (mut input, mut clock, _) = replay(vec![Key::Enter]);
    input.next_key(0);
    clock.sleep(2000);
    assert_eq!((clock.now(), clock.slept.clone()), (at(0, 37), vec![2000]));
}

#[test]
#[should_panic(expected = "replay: keys ran out after 2 keys")]
fn keys_running_out_fails_with_the_key_count() {
    let (mut input, _, _) = replay(vec![Key::Enter, Key::Char('2')]);
    for _ in 0..3 {
        input.next_key(0);
    }
}

/// QUAL 3 (PR-170): a poll answers "ready" while a key is left, and keeps it; after the last key it fails as a read does, so a
/// recording that ends in the phone's wrong-number loop stops there instead of polling for ever.
#[test]
#[should_panic(expected = "replay: keys ran out after 1 keys")]
fn a_poll_after_the_last_key_fails_with_the_key_count() {
    let (mut input, _, _) = replay(vec![Key::Enter]);
    assert!(input.key_pressed() && input.key_pressed());
    assert_eq!(input.next_key(0), Some(Key::Enter));
    input.key_pressed();
}

/// KOM-237: the replay's line entry is the adapter's editor (`CrtLine`), which reads an F-key and drops it (1400:03A7).
#[test]
fn a_line_entry_drops_a_function_key() {
    let (mut input, _, _) = replay(vec![Key::Char('a'), Key::F(1), Key::Enter]);
    assert_eq!(input.read_line(10), "a");
}

/// R28 (PR-148 r1 QUAL 1): the replay keeps a line's characters by the rule the terminal's editor keeps them by
/// (`is_line_char`), so a character the real port drops never reaches the use case.
#[test]
fn a_line_entry_drops_a_character_outside_the_line_rule() {
    let (mut input, _, _) = replay(vec![Key::Char('1'), Key::Char('\u{FF11}'), Key::Char('\u{2116}'), Key::Enter]);
    assert_eq!(input.read_line(126), "1");
}

/// KOM-237: as in the adapter's editor, a character past `max` is dropped (1400:03D8).
#[test]
fn a_line_entry_drops_characters_past_max() {
    let (mut input, _, _) = replay("abc".chars().map(Key::Char).chain([Key::Enter]).collect());
    assert_eq!(input.read_line(2), "ab");
}

#[test]
#[should_panic(expected = "the clock passed midnight after 116757 keys")]
fn the_clock_rejects_passing_midnight() {
    let (mut input, clock, _) = replay(vec![Key::Enter; 116_757]); // 12 h = 4,320,000 hundredths = 116,756.8 keys
    for _ in 0..116_756 {
        input.next_key(0);
    }
    assert_eq!(clock.now(), Timestamp { hour: 23, minute: 59, second: 59, hundredths: 72, ..START });
    input.next_key(0);
    clock.now();
}

#[test]
fn the_presenter_tags_each_view_with_the_keys_read() {
    let (mut input, _, mut presenter) = replay(vec![Key::Enter]);
    presenter.show(View::Text(Line::msg("test_unknown_a")));
    input.next_key(0);
    presenter.show(View::Text(Line::msg("test_unknown_b")));
    assert_eq!(presenter.views_after(1).flat_map(|v| v.ids()).map(|i| i.0).collect::<Vec<_>>(), ["test_unknown_b"]);
}

#[test]
#[should_panic(expected = "replay: F0 is not a key the original reads (F1 to F10)")]
fn the_replay_rejects_f0() {
    replay(vec![Key::Enter, Key::F(0)]);
}

#[test]
#[should_panic(expected = "replay: F11 is not a key the original reads (F1 to F10)")]
fn the_replay_rejects_f11() {
    replay(vec![Key::F(11)]);
}

#[test]
#[should_panic(expected = "replay: keys ran out after 1 keys")]
fn a_line_entry_without_enter_fails_with_the_key_count() {
    let (mut input, _, _) = replay(vec![Key::Char('a')]);
    input.read_line(10);
}

// ---- The stage runner's end signal (test-strategy § 3, KOM-79 QUAL 5) ----

#[test]
fn a_stage_ends_when_the_game_asks_for_one_key_more() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 3, |rig| {
        for _ in 0..=3 {
            rig.input.next_key(0); // the 4th read is the end signal; the bound stops a broken fake from spinning
        }
    });
    assert_eq!(rig.input.consumed(), 3);
}

#[test]
#[should_panic(expected = "the game ended with 2 of 3 keys read")]
fn a_stage_rejects_unread_keys() {
    let run = Run::load(BANK_SEED).unwrap();
    play_keys(&run, 3, |rig| {
        rig.input.next_key(0);
        rig.input.next_key(0);
    });
}

#[test]
#[should_panic(expected = "a fault in the game")]
fn a_stage_passes_on_any_other_panic() {
    let run = Run::load(BANK_SEED).unwrap();
    play_keys(&run, 3, |_| panic!("a fault in the game"));
}

#[test]
fn a_stage_checks_text_ids_and_noted_memory() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 9, |rig| {
        for _ in 0..9 {
            rig.input.next_key(0);
        }
        rig.presenter.show(View::MessageBox { title: Line::msg("str_0ab6_18df"), text: Line::msg("str_0ab6_18e6") });
        rig.note("oil_price_bc[1]", &[0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72]);
    });
    let row = |f: &str| run.rows.iter().find(|r| r.keys == 9 && r.field == f).cloned();
    assert_eq!(check(&rig, &row("str_0ab6_18df").unwrap()), Ok(()));
    let mem = Row { keys: 9, ..run.rows.iter().find(|r| r.keys == 7 && r.field == "oil_price_bc[1]").unwrap().clone() };
    assert_eq!(check(&rig, &mem), Ok(()));
    assert!(check(&rig, &Row { value: "000000000000".into(), ..mem }).is_err());
    assert!(check(&rig, &Row { keys: 8, ..row("str_0ab6_18df").unwrap() }).is_err());
    assert!(check(&rig, &Row { field: "str_0000_1e29".into(), ..row("str_0ab6_18df").unwrap() }).is_err());
}

/// Reads `n` keys, then one more: the end signal of a stage of `n` keys.
fn read_keys(rig: &mut Rig, n: usize) {
    for _ in 0..=n {
        rig.input.next_key(0);
    }
}

#[test]
#[should_panic(expected = "no rows to check")]
fn a_stage_with_no_rows_fails() {
    stage(BANK_SEED, 1..=4, Rows::Views, |rig| read_keys(rig, 4)); // the first row is at key 5
}

#[test]
fn a_memory_stage_checks_only_mem_rows() {
    // key 6 has the screen row `name a` (not checked by a memory stage) and the mem row `oil_price_bc[1] 000000000000`
    stage(BANK_SEED, 6..=6, Rows::Memory, |rig| {
        for _ in 0..6 {
            rig.input.next_key(0);
        }
        rig.note("oil_price_bc[1]", &[0; 6]);
        rig.input.next_key(0);
    });
}

#[test]
#[should_panic(expected = "1 of 1 rows fail")]
fn a_memory_value_noted_after_other_keys_fails() {
    stage(BANK_SEED, 6..=6, Rows::Memory, |rig| {
        for _ in 0..5 {
            rig.input.next_key(0);
        }
        rig.note("oil_price_bc[1]", &[0; 6]); // after 5 keys, the row is after 6
        read_keys(rig, 1);
    });
}

#[test]
fn a_field_without_a_lookup_fails() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 0, |_| {});
    // Every recorded field has a lookup since UC8 added `bank`, so the row is a recorded one with its field renamed.
    let row = Row { field: "no_such_field".into(), ..run.rows.iter().find(|r| r.field == "account").unwrap().clone() };
    assert!(check(&rig, &row).unwrap_err().contains("no lookup for field `no_such_field`"));
}

// ---- The run reader (KOM-98 test case 5: one test per rejection) ----

#[test]
fn every_golden_run_loads_with_its_keys_and_rows() {
    let s = 0x1234_5678;
    for (name, seed, keys, rows) in [
        (BANK_SEED, s, 11, 20),
        ("checklist-s01", s, 10, 12),
        ("checklist-s02", s, 14, 12),
        ("checklist-s03", s, 12, 9),
        ("checklist-s10", s, 11, 13),
        (WEEK, 0x1234_572C, 52, 120), // run.in `seed 2c573412`
        (YEAR, s, 1997, 450),
        // the targeted recordings (KOM-184, KOM-185; seeds as their PRs give the LongInt)
        (RELATIVE, 0x1234_56D7, 49, 40),
        (BANKFAIL, 0x1234_5699, 125, 167),
        (DECREE, 0x1234_576A, 17, 56),
        (OILSHOCK, 0x1234_56EA, 136, 108),
        (PARCEL, 0x1234_5AB2, 33, 74),
        (PHONE, 0x1234_567F, 71, 78),
        (MAFIA, 0x1234_7068, 438, 326),
        (STRANGER, 0x1234_56EA, 363, 293),
        (RACE, 0x1234_5719, 45, 82),
        (SLOT, 0x1234_57FE, 136, 139),
        (ROULETTE, 0x1234_56EB, 71, 213),
        (VISITS, s, 217, 1072), // KOM-249 (ST9)
        (VISITS_TWO, s, 50, 1071), // KOM-253 (ST10)
    ] {
        let run = Run::load(name).unwrap();
        assert_eq!((run.seed, run.keys.len(), run.rows.len()), (seed, keys, rows), "{name}");
    }
}

fn bank_seed_row(row: &str) -> Result<Vec<Row>, String> {
    Run::load(BANK_SEED).unwrap().parse_expect(row)
}

#[test]
fn good_rows_read_with_their_source() {
    let rows = bank_seed_row("2\t5\tname\t<empty>\tscreens/02.txt:13\n4\t7\toil_price_bc[1]\t842e60a58b72\tmem DS:44DA").unwrap();
    assert_eq!(rows[0].source, Source::Screen { file: "screens/02.txt".into(), line: 13 });
    assert_eq!((rows[0].value.as_str(), rows[1].source.clone()), ("", Source::Memory { addr: "DS:44DA".into() }));
}

fn rejects(row: &str, why: &str) {
    let e = bank_seed_row(row).unwrap_err();
    assert!(e.contains(why), "{row:?} gave {e:?}, not {why:?}");
}

#[test]
fn a_row_without_five_fields_is_rejected() {
    rejects("2\t5\tname\t<empty>", "5 tab-separated fields");
}

#[test]
fn a_dump_that_is_not_a_number_is_rejected() {
    rejects("x\t5\tname\t<empty>\tscreens/02.txt:13", "dump \"x\" is not a number");
}

#[test]
fn keys_that_are_not_a_number_are_rejected() {
    rejects("2\tfive\tname\t<empty>\tscreens/02.txt:13", "keys \"five\" is not a number");
}

#[test]
fn a_dump_that_was_not_taken_is_rejected() {
    rejects("9\t11\tname\ta\tscreens/08.txt:13", "dump 9 was not taken");
}

#[test]
fn keys_off_the_dump_alignment_are_rejected() {
    rejects("2\t6\tname\t<empty>\tscreens/02.txt:13", "dump 2 follows 5 keys");
}

#[test]
fn an_empty_field_is_rejected() {
    rejects("2\t5\t\t<empty>\tscreens/02.txt:13", "empty field");
}

#[test]
fn an_empty_value_is_rejected() {
    rejects("2\t5\tname\t\tscreens/02.txt:13", "empty value");
}

#[test]
fn a_source_without_a_line_is_rejected() {
    rejects("2\t5\tname\t<empty>\tscreens/02.txt", "`FILE:LINE` or `mem SEG:OFF` expected");
}

#[test]
fn a_file_outside_the_run_is_rejected() {
    rejects("2\t5\tname\t<empty>\t../checklist-s01/main.txt:13", "is not dump 2's screen");
}

#[test]
fn a_missing_file_is_rejected() {
    // checklist-s01 has no screens/02.txt: the bank-seed script read against another run's directory
    let run_in = std::fs::read_to_string(run_dir(BANK_SEED).join("run.in")).unwrap();
    let e = Run::parse(run_dir("checklist-s01"), &run_in, "2\t5\tname\t<empty>\tscreens/02.txt:13").err().unwrap();
    assert!(e.contains("screens/02.txt: No such file"), "{e}");
}

// The review round 1 probes (SPEC 1, QUAL 1, QUAL 2): each was accepted before fix round 1.

#[test]
fn another_dumps_screen_is_rejected() {
    rejects("2\t5\taccount\t43375\tscreens/07.txt:5", "screens/07.txt is not dump 2's screen");
}

#[test]
fn empty_on_a_line_with_no_empty_field_is_rejected() {
    rejects("2\t5\tname\t<empty>\tscreens/02.txt:1", "no empty field on screens/02.txt:1");
}

#[test]
fn empty_on_a_line_whose_fields_are_filled_is_rejected() {
    rejects("7\t10\taccount\t<empty>\tscreens/07.txt:5", "no empty field on screens/07.txt:5");
}

#[test]
fn a_value_inside_a_longer_field_is_rejected() {
    rejects("7\t10\taccount\t1\tscreens/07.txt:5", "\"1\" is not a whole field on screens/07.txt:5");
}

#[test]
fn the_final_file_backs_the_last_dump() {
    let run = Run::load("checklist-s01").unwrap();
    assert!(run.rows.iter().all(|r| r.source == Source::Screen { file: "main.txt".into(), line: r_line(r) }));
}

fn r_line(r: &Row) -> usize {
    match r.source {
        Source::Screen { line, .. } => line,
        Source::Memory { .. } => 0,
    }
}

#[test]
fn a_line_past_the_end_of_the_file_is_rejected() {
    rejects("2\t5\tname\t<empty>\tscreens/02.txt:99", "has no line 99");
}

#[test]
fn a_value_not_on_its_line_is_rejected() {
    rejects("3\t6\tname\tb\tscreens/03.txt:13", "\"b\" is not a whole field on screens/03.txt:13");
}

#[test]
fn a_memory_address_with_no_memdump_is_rejected() {
    rejects("4\t7\toil_price_bc[1]\t842e60a58b72\tmem DS:0000", "no `memdump` of that address");
}

#[test]
fn memory_bytes_unlike_the_recording_are_rejected() {
    rejects("4\t7\toil_price_bc[1]\t000000000000\tmem DS:44DA", "holds 842e60a58b72");
}

fn parse_run_in(run_in: &str) -> Result<Run, String> {
    Run::parse(run_dir(BANK_SEED), run_in, "")
}

#[test]
fn a_run_without_a_seed_value_is_rejected() {
    let e = parse_run_in("seed none\nclock vclock\nkeys enter\ndump start 30 every 10 count 1\n").err().unwrap();
    assert!(e.contains("needs a seed"), "{e}");
}

#[test]
fn a_run_the_stand_rejects_is_rejected() {
    let e = parse_run_in("seed 78563412\nkeys enter\ndump start 30 every 10 count 1\n").err().unwrap();
    assert!(e.starts_with("run.in: `clock vclock` is required"), "{e}");
}

#[test]
fn stand_keys_with_no_key_of_the_original_are_rejected() {
    for name in ["tab", "f11", "f12"] {
        assert_eq!(key(name), Err(format!("key `{name}` is not one the original reads")));
    }
    let e = parse_run_in("seed 78563412\nclock vclock\nkeys enter tab\ndump start 30 every 10 count 1\n").err().unwrap();
    assert!(e.contains("key `tab`"), "{e}");
}

#[test]
fn stand_keys_map_to_the_keys_of_the_original() {
    let names = ["enter", "esc", "bs", "space", "f1", "f10", "a", "z", "0", "9", "up", "down", "left", "right"];
    let keys: Vec<Key> = names.iter().map(|n| key(n).unwrap()).collect();
    let want = [Key::Enter, Key::Esc, Key::Backspace, Key::Char(' '), Key::F(1), Key::F(10), Key::Char('a'), Key::Char('z')];
    // the arrows as the market reads them (app/src/market.rs UP, DOWN, LEFT, RIGHT; 0000:2BAC-2BE7)
    let arrows = [Key::Other(0xC8), Key::Other(0xD0), Key::Other(0xCB), Key::Other(0xCD)];
    assert_eq!(keys, [&want[..], &[Key::Char('0'), Key::Char('9')], &arrows[..]].concat());
}

#[test]
fn the_seed_is_the_longint_of_the_run_in_bytes() {
    let run = parse_run_in("seed 78563412\nclock vclock\nkeys enter\ndump start 30 every 10 count 1\n").unwrap();
    assert_eq!(run.seed, 0x1234_5678); // the bytes 78 56 34 12 at DS:1D08, little-endian (test-strategy § 3)
}

/// The panel lookups find the recorded value and nothing else: one digit or one name off fails for each kind of field.
#[test]
fn the_panel_lookups_reject_other_values() {
    let run = Run::load("checklist-s01").unwrap();
    let rig = play_keys(&run, 10, play);
    let row = |f: &str| run.rows.iter().find(|r| r.field == f).unwrap().clone();
    for (field, other) in [("account", "43376"), ("date", "1-Feb-2000"), ("weekday", "Пятница"), ("BC", "14"), ("house_fee_rate", "8.1%")] {
        assert_eq!(check(&rig, &row(field)), Ok(()), "{field}");
        assert!(check(&rig, &Row { value: other.into(), ..row(field) }).is_err(), "{field} = {other}");
    }
}

/// A panel row reads the latest panel drawn at or before its key (KOM-109 Q2). Before the first panel there is none, so the row
/// fails: in checklist S1 the registration takes keys 1 to 7 and the first panel comes after them.
#[test]
fn a_panel_row_fails_when_no_panel_was_drawn_by_its_key() {
    let run = Run::load("checklist-s01").unwrap();
    let rig = play_keys(&run, 10, play);
    let first = rig.presenter.views.iter().find(|(_, v)| matches!(v, View::Panel(_))).map(|(k, _)| *k).unwrap();
    let account = run.rows.iter().find(|r| r.field == "account").unwrap().clone();
    assert_eq!(check(&rig, &Row { keys: first, ..account.clone() }), Ok(()));
    assert!(check(&rig, &Row { keys: first - 1, ..account }).is_err());
}

/// A synthetic rig on the key script `keys` with the views recorded with their key tags. R28: like `RecordingPresenter`, which tags each view
/// with the live key count (`support/replay.rs`), the tags never fall and never pass the script's keys, and a panel holds the
/// stat lines `app::main_screen::panel` draws, in its order.
fn rig_with(script: Vec<Key>, views: Vec<(usize, View)>) -> Rig {
    let keys = script.len();
    let (input, clock, mut presenter) = replay(script);
    let mut last = 0;
    for (k, v) in views {
        assert!(k >= last, "rig_with: key tag {k} after {last}; the recorder's tags never fall");
        assert!(k <= keys, "rig_with: key tag {k} past the script's {keys} keys");
        if let View::Panel(p) = &v {
            check_panel(p);
        }
        last = k;
        presenter.views.push((k, v));
    }
    Rig { input, clock, presenter, random: OriginalRandom::new(0), memory: vec![], line_open: Cell::new(false), entered: vec![] }
}

/// R28 (PR-110a QUAL 1, r2 QUAL 1): a panel `app::main_screen::panel` can produce. Its stat lines are its eleven, in its order,
/// each one row; the four money lines carry one `Param::Money` with the unit (`PrintStatLine`), the underline none, and the
/// seven other lines one `Param::Text` (`Str` and `format!` output); the weekday colour is
/// 4 on Saturday and Sunday and 5 otherwise (0000:16BE-16CF); the rows are blanked exactly on days divisible by 7 (0000:16F4).
fn check_panel(p: &Panel) {
    let ids: Vec<MessageId> = p.stats.iter().flat_map(|l| l.ids()).collect();
    assert_eq!(ids, STAT_IDS.map(MessageId), "rig_with: a panel without the stat lines panel() draws");
    for line in &p.stats {
        let [Piece::Msg(id, params)] = line.0.as_slice() else { panic!("rig_with: stat line {line:?} is not one row") };
        match id.0 {
            "str_0000_1146" => assert!(params.is_empty(), "rig_with: the underline has no parameter"),
            _ => assert_eq!(params.len(), 1, "rig_with: stat line {} without its one parameter", id.0),
        }
        match (MONEY_IDS.contains(&id.0), params.first()) {
            (true, Some(Param::Money(m))) => assert!(m.unit(), "rig_with: stat line {} is money with its unit in panel()", id.0),
            (true, _) => panic!("rig_with: stat line {} is money in panel()", id.0),
            (false, Some(p)) => assert!(matches!(p, Param::Text(_)), "rig_with: stat line {} is text in panel()", id.0),
            (false, None) => {}
        }
    }
    let colour = if p.weekday > 5 { 4 } else { 5 };
    assert_eq!(p.weekday_colour, colour, "rig_with: weekday {} is drawn in colour {colour}", p.weekday);
    assert_eq!(p.blank_rows, p.day % 7 == 0, "rig_with: rows are blanked exactly on days divisible by 7");
}
const ACCOUNT: &str = "str_0000_1106";
/// The stat lines of `app::main_screen::panel`, in its order (the underline `str_0000_1146` has no parameter).
const STAT_IDS: [&str; 11] = [
    ACCOUNT, "str_0000_1116", "str_0000_1126", "str_0000_1136", "str_0000_1146", "str_0000_116b", "str_0000_117a", "str_0000_118b",
    "str_0000_119f", "str_0000_11b3", "str_0000_11c5",
];
/// The stat lines `panel()` gives `FormatMoney` amounts (`bank.md` rule 21).
const MONEY_IDS: [&str; 4] = [ACCOUNT, "str_0000_1116", "str_0000_1126", "str_0000_1136"];

fn money_param(money: i32) -> Vec<Param> {
    vec![Param::Money(domain::money::format_money(Real48::from_i32(money), true).unwrap())]
}

/// One panel as the real `app::main_screen::panel` draws it, with `money` in player 1's account.
fn panel_views(keys: usize, money: i32) -> Vec<(usize, View)> {
    let mut g = two_player_game();
    g.turns.current = 1;
    g.start.players[0].money = Real48::from_i32(money);
    vec![(keys, View::Panel(app::main_screen::panel(&g).unwrap()))]
}

/// `panel_views(1, 1)` with `change` applied to its panel.
fn changed_panel(change: impl FnOnce(&mut Panel)) -> Vec<(usize, View)> {
    let mut views = panel_views(1, 1);
    let View::Panel(p) = &mut views[0].1 else { unreachable!() };
    change(p);
    views
}

#[test]
#[should_panic(expected = "the recorder's tags never fall")]
fn rig_with_rejects_falling_key_tags() {
    rig_with(vec![Key::Enter; 2], [panel_views(2, 1), panel_views(1, 2)].concat());
}

#[test]
#[should_panic(expected = "past the script's 1 keys")]
fn rig_with_rejects_a_tag_past_the_keys() {
    rig_with(vec![Key::Enter], panel_views(2, 1));
}

#[test]
#[should_panic(expected = "a panel without the stat lines panel() draws")]
fn rig_with_rejects_a_panel_without_its_stat_lines() {
    rig_with(vec![Key::Enter], changed_panel(|p| drop(p.stats.pop())));
}

#[test]
#[should_panic(expected = "stat line str_0000_11c5 without its one parameter")]
fn rig_with_rejects_a_stat_line_without_its_parameter() {
    rig_with(vec![Key::Enter], changed_panel(|p| p.stats[10] = Line::msg("str_0000_11c5")));
}

#[test]
#[should_panic(expected = "stat line str_0000_1116 is money in panel()")]
fn rig_with_rejects_text_where_panel_gives_money() {
    rig_with(vec![Key::Enter], changed_panel(|p| p.stats[1] = Line::with("str_0000_1116", vec![Param::Text("0".into())])));
}

#[test]
#[should_panic(expected = "stat line str_0000_118b is text in panel()")]
fn rig_with_rejects_an_int_where_panel_gives_text() {
    rig_with(vec![Key::Enter], changed_panel(|p| p.stats[7] = Line::with("str_0000_118b", vec![Param::Int(9)])));
}

#[test]
#[should_panic(expected = "stat line str_0000_1106 is money with its unit in panel()")]
fn rig_with_rejects_money_without_its_unit() {
    let no_unit = vec![Param::Money(domain::money::format_money(Real48::from_i32(1), false).unwrap())];
    rig_with(vec![Key::Enter], changed_panel(|p| p.stats[0] = Line::with(ACCOUNT, no_unit)));
}

#[test]
#[should_panic(expected = "is not one row")]
fn rig_with_rejects_a_stat_line_of_two_rows() {
    rig_with(vec![Key::Enter], changed_panel(|p| p.stats[4] = Line::msg("str_0000_1146").then(Line::name("a"))));
}

#[test]
#[should_panic(expected = "the underline has no parameter")]
fn rig_with_rejects_an_underline_with_a_parameter() {
    rig_with(vec![Key::Enter], changed_panel(|p| p.stats[4] = Line::with("str_0000_1146", vec![Param::Text("x".into())])));
}

#[test]
#[should_panic(expected = "is drawn in colour")]
fn rig_with_rejects_a_weekday_colour_unlike_the_weekday() {
    rig_with(vec![Key::Enter], changed_panel(|p| p.weekday_colour = if p.weekday > 5 { 5 } else { 4 }));
}

#[test]
#[should_panic(expected = "rows are blanked exactly on days divisible by 7")]
fn rig_with_rejects_blank_rows_on_another_day() {
    rig_with(vec![Key::Enter], changed_panel(|p| p.blank_rows = p.day % 7 != 0));
}

fn account_row(keys: usize, value: &str) -> Row {
    let run = Run::load(BANK_SEED).unwrap();
    Row { keys, value: value.into(), ..run.rows.iter().find(|r| r.field == "account").unwrap().clone() }
}

/// KOM-137 r1 QUAL 1: with panels at keys 1 and 2, a row at key 2 reads the second (`rposition`, not `position`), and a row at
/// key 1 the first.
#[test]
fn a_panel_row_reads_the_latest_panel() {
    let rig = rig_with(vec![Key::Enter; 2], [panel_views(1, 100), panel_views(2, 200)].concat());
    assert_eq!(check(&rig, &account_row(2, "200")), Ok(()));
    assert!(check(&rig, &account_row(2, "100")).is_err());
    assert_eq!(check(&rig, &account_row(1, "100")), Ok(()));
}

/// KOM-137 r1 QUAL 1: a panel field is read from a panel only; a text view drawn after it with a panel id is not part of it.
#[test]
fn a_panel_ends_at_its_last_view() {
    let later = View::Text(Line::with(ACCOUNT, money_param(999)));
    let rig = rig_with(vec![Key::Enter], [panel_views(1, 100), vec![(1, later)]].concat());
    assert_eq!(check(&rig, &account_row(1, "100")), Ok(()));
    assert!(check(&rig, &account_row(1, "999")).is_err());
}

/// UC8: the `bank` row reads the title of the visit open at its key, drawn at its F1; before the F1 it fails.
#[test]
fn the_bank_row_reads_its_visits_title() {
    let run = Run::load("checklist-s03").unwrap();
    let rig = play_keys(&run, 12, play);
    let bank = run.rows.iter().find(|r| r.field == "bank").unwrap().clone();
    let drawn = rig.presenter.views.iter().find(|(_, v)| matches!(v, View::BankTable { .. })).map(|(k, _)| *k).unwrap();
    assert_eq!((drawn, bank.keys), (11, 12));
    assert_eq!(check(&rig, &bank), Ok(()));
    assert!(check(&rig, &Row { keys: drawn - 1, ..bank }).is_err());
}

/// UC8 (review round 1, SPEC 4): a title from an earlier visit does not pass a row of a later visit that drew none.
#[test]
fn a_title_from_an_earlier_visit_does_not_pass() {
    let title = |k| (k, View::BankTable { lent: vec![" ".repeat(10); 12], credit: vec![" ".repeat(10); 12] });
    let row = Row { keys: 3, ..Run::load("checklist-s03").unwrap().rows.into_iter().find(|r| r.field == "bank").unwrap() };
    let rig = rig_with(vec![Key::F(1), Key::Esc, Key::F(1)], vec![title(1)]);
    assert!(check(&rig, &row).is_err());
    let rig = rig_with(vec![Key::F(1), Key::Esc, Key::F(1)], vec![title(1), title(3)]);
    assert_eq!(check(&rig, &row), Ok(()));
}

// ---- The panel and the name-first lines through the real `MessagesUk` (KOM-110, KOM-131 F3, KOM-101 Q2) ----

fn uk(id: &'static str) -> String {
    use app::ports::Messages;
    adapter_messages::MessagesUk::new().unwrap().text(MessageId(id), &[]).unwrap()
}

/// The text between the two `║` of line `line` (1-based) of a recorded screen.
fn boxed_text(run: &str, screen: &str, line: usize) -> String {
    let text = std::fs::read_to_string(run_dir(run).join("screens").join(screen)).unwrap();
    let l = text.lines().nth(line - 1).unwrap();
    l.split('║').nth(1).unwrap().trim().to_string()
}

/// KOM-131 F3: the panel after the first tick of `bank-seed-78563412-aligned` (key 10, `screens/07.txt` lines 5 and 6) through
/// `MessagesUk`: «Сегодня : 1-Jan-2000» and «Суббота» with each Russian row swapped for its Ukrainian one at the same place, no
/// colour digit, and no blank rows on the 1st.
#[test]
fn the_panel_renders_through_messages_uk_as_the_recording() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 10, play);
    let p = latest_panel(&rig, 10).unwrap();
    let shown = adapter_terminal::text::panel(p, &adapter_messages::MessagesUk::new().unwrap()).unwrap();
    let recorded = boxed_text(BANK_SEED, "07.txt", 5);
    assert_eq!(recorded, "Сегодня : 1-Jan-2000");
    let want = recorded.replace(&russian("str_0000_10e3"), &uk("str_0000_10e3")).replace(&russian("ds_0568"), &uk("ds_0568"));
    assert_eq!(shown.date, want);
    assert_eq!((shown.weekday.trim(), boxed_text(BANK_SEED, "07.txt", 6)), (uk("ds_0550").trim(), russian("ds_0550").trim().to_string()));
    assert!(shown.blank_rows.is_empty());
}

/// KOM-131 F3: on a day divisible by 7 the panel blanks four rows, and their text through `MessagesUk` is blanks only, with no row
/// number (0000:16F4-1724); the date is `14-Січ-2000`.
#[test]
fn the_blank_rows_render_as_blanks() {
    let p = Panel { day: 14, month: 1, year: 2000, weekday: 5, weekday_colour: 5, blank_rows: true, stats: vec![] };
    let shown = adapter_terminal::text::panel(&p, &adapter_messages::MessagesUk::new().unwrap()).unwrap();
    assert_eq!(shown.blank_rows, vec![" ".repeat(24); 4]);
    assert_eq!(shown.date, format!("{}14-{}-2000", uk("str_0000_10e3"), uk("ds_0568")));
    assert_eq!(shown.weekday, uk("ds_0544"));
}

/// The text of a box view through `MessagesUk`.
fn box_text(v: &View) -> String {
    match v {
        View::MessageBox { text, .. } => text.box_text(&adapter_messages::MessagesUk::new().unwrap()).unwrap(),
        v => panic!("{v:?} is not a box"),
    }
}

/// KOM-101 Q2: the quit box prints the name first, as checklist S10 recorded it: «a, Вы действительно хотите выйти [1 - Да]?»
/// with the Russian row swapped for the Ukrainian one.
#[test]
fn the_quit_box_prints_the_name_first() {
    let run = Run::load("checklist-s10").unwrap();
    let rig = play_keys(&run, 11, play);
    let quit_box = rig.presenter.views_after(11).find(|v| v.ids().contains(&MessageId("str_0000_5a66"))).unwrap();
    let text = std::fs::read_to_string(run_dir("checklist-s10").join("screens/00.txt")).unwrap();
    let recorded = text.lines().nth(16).unwrap().split('│').nth(2).unwrap().trim().to_string();
    assert_eq!(box_text(quit_box), recorded.replace(&russian("str_0000_5a66"), &uk("str_0000_5a66")));
}

/// KOM-101 Q2: the greeting is `player_names[p] + '   Приступайте к работе'` (`re/decomp/dc9.pas:173`, 0AB6:2005-203E).
#[test]
fn the_greeting_prints_the_name_first() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 7, play);
    let greeting = rig.presenter.views.iter().find_map(|(_, v)| match v {
        View::Text(l) if l.ids().any(|i| i.0 == "str_0ab6_1c22") => Some(l.text(&adapter_messages::MessagesUk::new().unwrap()).unwrap()),
        _ => None,
    });
    assert_eq!(greeting, Some(format!("a{}", uk("str_0ab6_1c22"))));
}

/// KOM-128 r1 SPEC 5: the `NextPlayer` box prints the name first, «<name>, теперь Ваша очередь» (0DB6:1543-157A): player 2 of 2
/// quits and the turn goes to player 1, «a».
#[test]
fn the_next_player_box_prints_the_name_first() {
    let (input, clock, presenter) = replay(vec![Key::Char('1'), Key::Enter]);
    let mut rig = Rig { input, clock, presenter, random: OriginalRandom::new(0), memory: vec![], line_open: Cell::new(false), entered: vec![] };
    let mut g = two_player_game();
    let mut p = Ports { presenter: &mut rig.presenter, input: &mut rig.input, clock: &mut rig.clock, random: &mut rig.random, speaker: &mut Quiet, log: &mut app::ports::NoLog };
    assert_eq!(quit(&mut g, &mut p), QuitEnd::PlayOn);
    let (_, last) = rig.presenter.views.last().unwrap();
    assert_eq!(box_text(last), format!("a{}", uk("str_0db6_1475")));
}

/// Two players, player 2 to move, as the game starts them.
fn two_player_game() -> GameState {
    let mut random = OriginalRandom::new(0x1234_5678);
    let start = start_game(2, &mut random).unwrap();
    GameState {
        start,
        turns: Turns { current: 2, ..Turns::at_start(2) },
        calendar: Calendar::at_start(),
        accounts: [Accounts::default(); MAX_PLAYERS],
        names: vec!["a".into(), "b".into()],
        score: 0,
        sound_on: false,
        borrow_count: 0,
        events: domain::events::EventState::default(),
        music: None,
        high_scores: Default::default(),
        exchange: Default::default(),
    }
}

/// KOM-138 r1 SPEC 2: every view the five golden runs reach renders through the real `MessagesUk` with no `UnknownId`: each
/// line with its parameters, each panel, and every other id a view shows. It covers the ids these runs reach, not every id a use
/// case names.
#[test]
fn every_view_of_the_golden_runs_renders_through_messages_uk() {
    use app::ports::Messages;
    let uk = adapter_messages::MessagesUk::new().unwrap();
    for (name, keys) in [(BANK_SEED, 11), ("checklist-s01", 10), ("checklist-s02", 14), ("checklist-s03", 12), ("checklist-s10", 11)] {
        let rig = play_keys(&Run::load(name).unwrap(), keys, play);
        for (k, v) in &rig.presenter.views {
            let shown = match v {
                View::Text(l) => l.text(&uk).map(drop),
                View::MessageBox { title, text } => title.text(&uk).and(text.text(&uk)).map(drop),
                View::Panel(p) => adapter_terminal::text::panel(p, &uk).map(drop),
                _ => v.ids().into_iter().try_for_each(|id| uk.text(id, &[]).map(drop)),
            };
            assert_eq!(shown, Ok(()), "{name} after {k} keys: {v:?}");
        }
    }
}

// ---- The terminal's drawing of the recorded screens (KOM-110 PR-110b) ----

/// The views of `rig` drawn on a terminal canvas up to `keys` keys, each `MessageBox` taken down when the next key is read. Boxes
/// take their text from `boxes`, the rest from `MessagesUk`.
fn canvas_after(rig: &Rig, keys: usize, boxes: &dyn app::ports::Messages) -> adapter_terminal::draw::Canvas {
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let mut canvas = adapter_terminal::draw::Canvas::default();
    let mut read = 0;
    for (k, v) in rig.presenter.views.iter().filter(|(k, _)| *k <= keys) {
        if *k > read {
            canvas.close_box();
            read = *k;
        }
        let m: &dyn app::ports::Messages = if matches!(v, View::MessageBox { .. }) { boxes } else { &uk };
        canvas.show(v, m).unwrap();
    }
    if keys > read {
        canvas.close_box();
    }
    canvas
}

/// The corners, vertical edges and fill of a row, every other character as a blank: the geometry without the language. The
/// horizontal edges are left out because a window's title, longer in Russian or in Ukrainian, covers part of them.
fn frames(row: &str) -> String {
    row.chars().map(|c| if "┌┐┘└│╔╗╝╚║▒".contains(c) { c } else { ' ' }).collect()
}

fn recorded_rows(run: &str, screen: &str) -> Vec<String> {
    std::fs::read_to_string(run_dir(run).join("screens").join(screen)).unwrap().lines().map(String::from).collect()
}

/// The main screen after key 10 of `bank-seed-78563412-aligned` has the original's windows, frames and fill
/// (`screens/07.txt` rows 2 to 24), and the date at the original's place (row 5, column 7).
#[test]
fn the_main_screen_draws_as_the_recording() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 10, play);
    let canvas = canvas_after(&rig, 10, &adapter_messages::MessagesUk::new().unwrap());
    let recorded = recorded_rows(BANK_SEED, "07.txt");
    for row in 2..=24u8 {
        assert_eq!(frames(&canvas.screen.row_text(row)), frames(&recorded[usize::from(row) - 1]), "row {row}");
    }
    assert!(canvas.screen.row_text(5)[..].chars().skip(6).collect::<String>().starts_with(&format!("{} 1-{}-2000", uk("str_0000_10e3"), uk("ds_0568"))));
    assert_eq!(canvas.screen.cell(7, 5).fg, 0);
}

/// KOM-144: after key 10 each stat line of the right box starts its value at the column `screens/07.txt` shows, through
/// `MessagesUk`, whose labels carry no padding before ':'. A Ukrainian label longer than the Russian one moves its value right by
/// the difference only. The left box's rate lines are aligned instead (KOM-156, `the_rate_panel_aligns_*`).
#[test]
fn the_panel_values_stay_at_the_recorded_columns() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 10, play);
    let canvas = canvas_after(&rig, 10, &adapter_messages::MessagesUk::new().unwrap());
    let recorded = recorded_rows(BANK_SEED, "07.txt");
    // (screen row, first column of the box's inside from 0, label), as the recording shows them
    let lines = [
        (5, 34, "str_0000_1106"),
        (6, 34, "str_0000_1116"),
        (7, 34, "str_0000_1126"),
        (8, 34, "str_0000_1136"),
        (10, 34, "str_0000_116b"),
        (11, 34, "str_0000_117a"),
    ];
    for (row, from, id) in lines {
        let longer = uk(id).chars().count().saturating_sub(russian(id).chars().count());
        let want = value_column(&recorded[usize::from(row) - 1], from) + longer;
        assert_eq!(value_column(&canvas.screen.row_text(row), from), want, "{id}: {}", canvas.screen.row_text(row));
    }
}

/// KOM-156: the four rate lines of the left box (screen rows 11 to 14) as the real `panel()` and `MessagesUk` draw them over the
/// main screen: the 25 columns from screen column 5 (from 0: 4), where `WriteAt(4, _)` starts, and the cell of the box's right edge.
fn rate_rows(credit: u16, lent: u16, tax: i32, rating: i32) -> Vec<(String, char)> {
    let mut g = two_player_game();
    g.turns.current = 1;
    g.start.rates.credit_percent = credit;
    g.start.rates.lent_percent = lent;
    g.start.rates.income_tax = Real48::from_i32(tax);
    g.start.players[0].rating = Real48::from_i32(rating);
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let mut canvas = adapter_terminal::draw::Canvas::default();
    canvas.show(&View::MainScreen, &uk).unwrap();
    canvas.show(&View::Panel(app::main_screen::panel(&g).unwrap()), &uk).unwrap();
    (11..=14u8)
        .map(|row| {
            let text: Vec<char> = canvas.screen.row_text(row).chars().collect();
            (text[4..29].iter().collect(), text[29])
        })
        .collect()
}

/// KOM-156: with the largest value each line can print (credit 65535, a Word with no cap; lent 40, its cap; BC 861, the most
/// `Sqr(Ln(S) / 3.0)` reaches below 2^127; tax 145, the most `Round(BC / 6.0 * RandomReal + 1.0)` then reaches), the colons share
/// one column, each value has a blank after its colon, the values end in one column, the panel's 25th, and nothing covers the
/// box's edge.
#[test]
fn the_rate_panel_aligns_its_largest_values() {
    let rows = rate_rows(65535, 40, 145, 861);
    for (line, edge) in &rows {
        assert_eq!(*edge, '│', "the box's right edge: {line:?}");
        assert_eq!(line.chars().position(|c| c == ':'), Some(18), "the colon at panel column 19: {line:?}");
        assert_eq!(line.chars().nth(19), Some(' '), "a blank after the colon: {line:?}");
        assert_eq!(line.trim_end().chars().count(), 25, "the value ends at panel column 25 of 25: {line:?}");
    }
    assert!(rows[0].0.ends_with(": 65535"), "{:?}", rows[0].0);
    assert!(rows[3].0.ends_with(":   861"), "{:?}", rows[3].0);
}

/// KOM-156, the owner's screenshot: 7, 7, 1 and 15, the tax one digit wide. Each row is written out by hand.
#[test]
fn the_rate_panel_aligns_the_screenshot_values() {
    let lines: Vec<String> = rate_rows(7, 7, 1, 15).into_iter().map(|(line, _)| line).collect();
    assert_eq!(
        lines,
        ["Кредитна ставка   :     7", "Депозитна ставка  :     7", "Податок на доходи :     1", "Внутрішній індекс :    15"]
    );
}

/// The column, from 0, of the first non-blank after the first ':' at or after column `from`.
fn value_column(row: &str, from: usize) -> usize {
    let chars: Vec<char> = row.chars().collect();
    let colon = (from..chars.len()).find(|&i| chars[i] == ':').unwrap();
    (colon + 1..chars.len()).find(|&i| chars[i] != ' ').unwrap()
}

/// The bank window after key 11 (`screens/08.txt`): `DrawWindow(5, 10, 75, 20)` over the main screen (0000:1F5A).
#[test]
fn the_bank_window_draws_as_the_recording() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 11, play);
    let canvas = canvas_after(&rig, 11, &adapter_messages::MessagesUk::new().unwrap());
    let recorded = recorded_rows(BANK_SEED, "08.txt");
    for row in 2..=24u8 {
        assert_eq!(frames(&canvas.screen.row_text(row)), frames(&recorded[usize::from(row) - 1]), "row {row}");
    }
}

/// The catalogue's Russian rows, so a box sizes to the text the recording shows. R28: like `MessagesUk` it answers an id it lacks
/// with `UnknownId` and reads the cell escapes the same way (`unescape`); it renders rows without parameters only and refuses
/// the rest, because the money format is the Ukrainian adapter's.
struct RussianRows;
impl app::ports::Messages for RussianRows {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, app::ports::MessageError> {
        assert!(params.is_empty(), "RussianRows: {} with parameters, which it does not render", id.0);
        russian_row(id.0).ok_or(app::ports::MessageError::UnknownId(id))
    }
    fn param(&self, p: &Param) -> Result<String, app::ports::MessageError> {
        panic!("RussianRows: a bare parameter {p:?}, which it does not render")
    }
}

/// R28: `RussianRows` renders no parameter, so it refuses a bare one.
#[test]
#[should_panic(expected = "RussianRows: a bare parameter")]
fn russian_rows_refuse_a_bare_parameter() {
    use app::ports::Messages;
    let _ = RussianRows.param(&Param::Int(3));
}

#[test]
fn russian_rows_answer_an_unknown_id_as_messages_uk_does() {
    use app::ports::{MessageError, Messages};
    let id = MessageId("test_unknown_row");
    assert_eq!(RussianRows.text(id, &[]), Err(MessageError::UnknownId(id)));
    assert_eq!(adapter_messages::MessagesUk::new().unwrap().text(id, &[]), Err(MessageError::UnknownId(id)));
}

#[test]
fn russian_rows_unescape_a_cell_as_messages_uk_does() {
    use app::ports::Messages;
    // `str_0ab6_1a6a` is the cell `\t`, the notice's corner glyph
    assert_eq!(RussianRows.text(MessageId("str_0ab6_1a6a"), &[]), Ok("\t".into()));
    assert_eq!(unescape(r"a\\b\x0bc\n"), Ok("a\\b\u{b}c\n".into()));
}

#[test]
fn russian_rows_refuse_an_escape_the_reader_refuses() {
    for bad in [r"\q", r"\x4", r"\xZZ", "a\\"] {
        assert!(unescape(bad).is_err(), "{bad:?}");
    }
}

#[test]
#[should_panic(expected = "RussianRows: str_0000_5a66 with parameters")]
fn russian_rows_refuse_parameters() {
    use app::ports::Messages;
    let _ = RussianRows.text(MessageId("str_0000_5a66"), &[Param::Int(1)]);
}

/// Checklist S10's quit box after key 11 sits where the original's does (`screens/00.txt`): drawn with the Russian rows, its
/// frame is the recording's (`CenterMessageBox`, 0DB6:08B1: w = 43, left 17, right 64) and its text starts at row 17, column 19,
/// name first, as recorded. Through `MessagesUk` the narrower box holds the Ukrainian row, name first, one blank after its edge.
#[test]
fn the_quit_box_draws_as_the_recording() {
    let run = Run::load("checklist-s10").unwrap();
    let rig = play_keys(&run, 11, play);
    let canvas = canvas_after(&rig, 11, &RussianRows);
    let recorded = recorded_rows("checklist-s10", "00.txt");
    for row in 2..=24u8 {
        assert_eq!(frames(&canvas.screen.row_text(row)), frames(&recorded[usize::from(row) - 1]), "row {row}");
    }
    let row_17 = |c: &adapter_terminal::draw::Canvas| c.screen.row_text(17).chars().skip(18).collect::<String>();
    let ru_text = recorded[16].chars().skip(18).collect::<String>();
    assert!(ru_text.starts_with(&row_17(&canvas).trim_end().to_string()), "{}", row_17(&canvas));
    let uk_canvas = canvas_after(&rig, 11, &adapter_messages::MessagesUk::new().unwrap());
    let uk_row = uk_canvas.screen.row_text(17);
    assert!(uk_row.contains(&format!("│ a{}", uk("str_0000_5a66"))), "{uk_row}");
}

/// Every string goes through the filter: a name with an OSC title sequence and a bidi override leaves no control, bidi or
/// invisible character on the screen.
#[test]
fn a_hostile_name_reaches_no_cell_raw() {
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let mut canvas = adapter_terminal::draw::Canvas::default();
    let name = "\u{1b}]0;pwned\u{7}\u{202e}\u{200b}x";
    canvas.show(&View::Text(Line::named(name, "str_0ab6_1c22")), &uk).unwrap();
    canvas.show(&View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named(name, "str_0db6_1475") }, &uk).unwrap();
    for row in 1..=25 {
        for col in 1..=80 {
            let c = canvas.screen.cell(col, row).ch as u32;
            assert!(!matches!(c, 0..=0x1f | 0x7f..=0x9f | 0x200b..=0x200f | 0x202a..=0x202e | 0x2066..=0x2069), "U+{c:04X} at {col},{row}");
        }
    }
}

/// The cells of row `row` of a recorded `.attrs` file: one attribute byte per column.
fn recorded_attrs(run: &str, screen: &str, row: usize) -> Vec<u8> {
    let text = std::fs::read_to_string(run_dir(run).join("screens").join(screen)).unwrap();
    let hex = text.lines().nth(row - 1).unwrap();
    (0..80).map(|k| u8::from_str_radix(&hex[2 * k..2 * k + 2], 16).unwrap()).collect()
}

/// PR-110b SPEC 4: the notice's field is filled with `$` (`intro_draw($24)`, 0AB6:1C6F-1C72), as `screens/02.txt` of
/// bank-seed shows it after key 5, around the notice window and the «Бюрократ» window. R51 (`spec/departures.md`, Remaster
/// credit): the notice is two rows taller, so screen rows 11 and 12 are its black field in columns 11 to 69, and «Бюрократ»
/// opens two rows lower, so the recording's rows 11 to 17 are the remake's rows 13 to 19.
#[test]
fn the_notice_field_is_dollars_as_recorded() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 5, play);
    let canvas = canvas_after(&rig, 5, &RussianRows);
    let recorded = recorded_rows(BANK_SEED, "02.txt");
    // the decoded screens drop trailing blanks, so both sides are compared as 80 columns
    let dollars = |row: &str| format!("{row:80}").chars().map(|c| if c == '$' { '$' } else { ' ' }).collect::<String>();
    for row in 2..=24u8 {
        let expected = match row {
            11 | 12 => (1..=80).map(|col| if (2..=10).contains(&col) || (70..=79).contains(&col) { '$' } else { ' ' }).collect(),
            13..=19 => dollars(&recorded[usize::from(row) - 3]),
            _ => dollars(&recorded[usize::from(row) - 1]),
        };
        assert_eq!(dollars(&canvas.screen.row_text(row)), expected, "row {row}");
    }
}

/// PR-110b SPEC 5: the key bar's names are red on grey and its titles black on grey: `TextBackground(15)` keeps bits 0 to 2
/// (1400:0273), so the recorded attributes are 74h and 70h (`screens/07.txt` row 25), not white.
#[test]
fn the_key_bar_is_on_grey_as_recorded() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 10, play);
    let canvas = canvas_after(&rig, 10, &adapter_messages::MessagesUk::new().unwrap());
    let recorded = recorded_attrs(BANK_SEED, "07.attrs", 25);
    for col in 1..=80u8 {
        let cell = canvas.screen.cell(col, 25);
        if cell.ch != ' ' {
            assert_eq!(cell.bg << 4 | cell.fg, recorded[usize::from(col) - 1], "column {col} «{}»", cell.ch);
        }
    }
}

/// R36: the key bar shows digits where the original printed F-keys, each digit in the column of the F-key's number
/// (`screens/07.txt` row 25: « F1» at 8-10, so «1» at 10), with the dashes and titles where they were.
#[test]
fn the_key_bar_shows_digits_at_the_recorded_columns() {
    let run = Run::load(BANK_SEED).unwrap();
    let rig = play_keys(&run, 10, play);
    let canvas = canvas_after(&rig, 10, &adapter_messages::MessagesUk::new().unwrap());
    let row = canvas.screen.row_text(25);
    let recorded = &recorded_rows(BANK_SEED, "07.txt")[24];
    for (digit, col) in [('1', 10), ('2', 18), ('3', 27), ('4', 36), ('9', 49)] {
        assert_eq!(row.chars().nth(col - 1), Some(digit), "column {col}: {row:?}");
        assert_eq!(recorded.chars().nth(col - 1), Some(digit), "the recorded F{digit} ends at column {col}");
        assert_eq!(row.chars().nth(col - 2), Some(' '), "no F before {digit}");
    }
    assert_eq!(row.trim_end(), "         1-Банк  2-Ринок  3-Біржа  4-Власність  9-Секретар  Esc-Вихід");
}

/// PR-110b SPEC 6: the sale's lines are written in colour 0 after its window (`TextColor(0)`, 0DB6:4886).
#[test]
fn the_sale_lines_are_black() {
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let mut canvas = adapter_terminal::draw::Canvas::default();
    canvas.show(&View::Text(Line::msg("str_0db6_4658")), &uk).unwrap();
    canvas.show(&View::Text(Line::msg("str_0db6_4671")), &uk).unwrap();
    let (col, row) = (13, 14); // the window's inside starts at (x1 + 1, y1 + 2) of DrawWindowBox(12, 12, 68, 21)
    assert_eq!((canvas.screen.cell(col, row).ch, canvas.screen.cell(col, row).fg), ('1', 0));
}

/// KOM-148 item 1 (Hunt 19 F1, PR-148 r1 SPEC 1): the sale act wraps and scrolls as Crt's `Write` does. `DrawTitledWindow(12,
/// 12, 68, 21)` (0DB6:4871) leaves `Window(13, 14, 67, 21)`: 55 columns, 8 rows. Crt steps the column after each character and
/// past WindMax.X goes to WindMin.X on the next row at once (1400:0526-0534, 1400:04A4-04B0); `WriteLn` is CR LF through the
/// same feed (1400:0474-0479), which on the last row scrolls the window up one row (1400:04D4-04EF). The act writes, in this
/// order: the car (0DB6:4421-447E, always), the house, oil (0DB6:4CDC-4D5C), land (0DB6:4F8A-5013), the lent line
/// (0DB6:50F6), the underline and the total (0DB6:525A-52C3), each ended by `WriteLn` (dc12.pas). Widths from the uk cells:
/// car 14 + 12 + 17 + 14 = 57, house 11 + 1 + 31 + 14 = 57, oil 11 + 6 + 11 + 14 + 9 + 14 = 65, land 11 + 6 + 9 + 14 + 9 + 14 =
/// 63; each wraps once. So car takes rows 14-15, house 16-17, oil 18-19, land 20-21, and its `WriteLn` on row 21 scrolls once;
/// the lent line, the underline and the total each scroll once more. The expected rows below are cut at 55 columns by hand.
#[test]
fn the_sale_act_wraps_and_scrolls_as_crt_does() {
    use domain::money::format_money;
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let mut canvas = adapter_terminal::draw::Canvas::default();
    let money = |n: i32, unit: bool| Param::Money(format_money(Real48::from_i32(n), unit).unwrap());
    let act = [
        Line::msg("str_0db6_4658"),
        Line::msg("str_0db6_4671").then(Line::of(MessageId("ds_1705"), vec![])).then(Line::with("str_0db6_4680", vec![money(5000, true)])),
        Line::with("str_0db6_4692", vec![Param::Int(3)]).then(Line::with("str_0db6_469a", vec![money(9000, true)])),
        Line::with("str_0db6_46be", vec![money(250, false)])
            .then(Line::with("str_0db6_46ca", vec![money(120, true)]))
            .then(Line::with("str_0db6_46d6", vec![money(30000, true)])),
        Line::with("str_0db6_46e0", vec![money(100, false)])
            .then(Line::with("str_0db6_46ec", vec![money(50, true)]))
            .then(Line::with("str_0db6_46d6", vec![money(5000, true)])),
    ];
    let rest = [
        Line::with("str_0db6_46f6", vec![Param::Text("45".into())]).then(Line::with("str_0db6_4703", vec![money(700, true)])),
        Line::msg("str_0db6_4711"),
        Line::with("str_0db6_4742", vec![money(1000, true)]),
    ];
    let inside = |c: &adapter_terminal::draw::Canvas, row: u8| -> String {
        c.screen.row_text(row).chars().skip(12).take(55).collect::<String>().trim_end().to_string()
    };
    let car = "1. Автомобіль ЛуАЗ-969     ...............   5000 гриве";
    let house = "2. Будинок 3-кімнатний    ................   9000 гриве";
    let oil = "3. Нафта -    250 Барел. по    120 гривень. Разом : 300";
    let land = "4. Земля -    100 акр. по     50 гривень. Разом :  5000";
    for line in act {
        canvas.show(&View::Text(line), &uk).unwrap();
    }
    // the car's first row has scrolled out; its "нь" is on row 14
    let after_land = ["нь", house, "нь", oil, "00 гривень", land, " гривень", ""];
    for (row, want) in (14..=21).zip(after_land) {
        assert_eq!(inside(&canvas, row), want, "after the land line, row {row}");
    }
    for line in rest {
        canvas.show(&View::Text(line), &uk).unwrap();
    }
    let lent = "5. Вам винні без 45 відсотків -    700 гривень";
    let underline = "_".repeat(48);
    let total = "Разом залишок боргу:  1000 гривень";
    let at_the_end = [oil, "00 гривень", land, " гривень", lent, &underline, total, ""];
    for (row, want) in (14..=21).zip(at_the_end) {
        assert_eq!(inside(&canvas, row), want, "at the end, row {row}");
    }
    assert_eq!(canvas.screen.cursor(), (13, 21), "after the last WriteLn the cursor is at the window's left edge on row 21");
    for row in 14..=21 {
        let (l, r) = (canvas.screen.cell(12, row).ch, canvas.screen.cell(68, row).ch);
        assert_eq!((l, r), ('│', '│'), "the frame beside row {row} does not scroll");
    }
}

/// PR-110b SPEC 3: `View::MainScreenRestore` puts back the screen the charts were drawn over (0AB6:1A3C-1A50).
#[test]
fn the_charts_are_taken_down_by_the_restore() {
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let mut canvas = adapter_terminal::draw::Canvas::default();
    canvas.show(&View::MainScreen, &uk).unwrap();
    let main = canvas.screen.clone();
    canvas.show(&View::Text(Line::msg("str_0ab6_12e1")), &uk).unwrap();
    canvas.show(&View::ChartBar { month: 1, height: 5 }, &uk).unwrap();
    assert_ne!(canvas.screen, main);
    canvas.show(&View::MainScreenRestore, &uk).unwrap();
    assert_eq!(canvas.screen, main);
}

// ---- QUAL 4 (PR-151): the replay refuses a recording that types an R36 alias where the remake reads it as a command ----

fn bank_seed_with(at: usize, key: Key) {
    let mut run = Run::load(BANK_SEED).unwrap();
    run.keys[at] = key;
    play_keys(&run, at + 1, play);
}

#[test]
#[should_panic(expected = "key 2 is ⌫ at the intro end")]
fn the_replay_refuses_backspace_at_the_intro_end() {
    bank_seed_with(1, Key::Backspace);
}

#[test]
#[should_panic(expected = "key 3 is ⌫ at the welcome box")]
fn the_replay_refuses_backspace_at_the_welcome_box() {
    bank_seed_with(2, Key::Backspace);
}

#[test]
#[should_panic(expected = "at the main loop, which R36 reads as F(1)")]
fn the_replay_refuses_a_digit_at_the_main_loop() {
    bank_seed_with(10, Key::Char('1')); // key 11, the F1 the main loop reads to open the bank (`screens/08.txt`)
}
