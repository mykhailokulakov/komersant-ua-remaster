#[allow(dead_code)]
mod support;

use app::ports::{Line, MessageError, MessageId, Messages, Param, View};
use domain::money::format_money;
use domain::real48::Real48;
use std::collections::BTreeMap;
use support::run::Run;
use support::screens::*;

const VISITS: (&str, usize) = ("visits-78563412", 29);
const VISITS_TWO: (&str, usize) = ("visits-two-78563412", 13);
const BANKFAIL: (&str, usize) = ("events-bankfail-99563412", 125);
const DECREE: (&str, usize) = ("events-decree-6a573412", 17);
const MAFIA: (&str, usize) = ("events-mafia-68703412", 438);
const OILSHOCK: (&str, usize) = ("events-oilshock-ea563412", 136);
const PARCEL: (&str, usize) = ("events-parcel-b25a3412", 33);
const PHONE: (&str, usize) = ("events-phone-7f563412", 66);
const RACE: (&str, usize) = ("events-race-19573412", 45);
const RELATIVE: (&str, usize) = ("events-relative-d7563412", 49);
const ROULETTE: (&str, usize) = ("events-roulette-eb563412", 54);
const SLOT: (&str, usize) = ("events-slot-fe573412", 136);
const STRANGER: (&str, usize) = ("events-stranger-ea563412", 363);
const WEEK: (&str, usize) = ("events-week-2c573412", 52);
const YEAR: (&str, usize) = ("events-year-78563412", 659);
const STAGES: [(&str, usize); 15] =
    [VISITS, VISITS_TWO, BANKFAIL, DECREE, MAFIA, OILSHOCK, PARCEL, PHONE, RACE, RELATIVE, ROULETTE, SLOT, STRANGER, WEEK, YEAR];

struct Compared {
    pages: BTreeMap<usize, Page>,
    shown: BTreeMap<usize, Shown>,
}

fn compared((name, last): (&str, usize)) -> Compared {
    let run = Run::load(name).unwrap();
    assert!(last <= run.keys.len(), "{name}: key {last} of {}", run.keys.len());
    let mut pages = recorded_pages(&run);
    pages.retain(|k, _| *k <= last);
    let at: Vec<usize> = pages.keys().copied().collect();
    Compared { shown: shown_at_reads(&run, last, &at), pages }
}

fn stage((name, last): (&str, usize)) {
    let c = compared((name, last));
    let mut faults = text_faults(name, &c.pages, &c.shown, &the_list());
    faults.extend(ukrainian_faults(name, &c.pages, &c.shown));
    assert!(faults.is_empty(), "{name}: {} faults\n{}", faults.len(), faults.join("\n"));
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn visits_screens() {
    stage(VISITS);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn visits_two_screens() {
    stage(VISITS_TWO);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn bankfail_screens() {
    stage(BANKFAIL);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn decree_screens() {
    stage(DECREE);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn mafia_screens() {
    stage(MAFIA);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn oilshock_screens() {
    stage(OILSHOCK);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn parcel_screens() {
    stage(PARCEL);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn phone_screens() {
    stage(PHONE);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn race_screens() {
    stage(RACE);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn relative_screens() {
    stage(RELATIVE);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn roulette_screens() {
    stage(ROULETTE);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn slot_screens() {
    stage(SLOT);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn stranger_screens() {
    stage(STRANGER);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn week_screens() {
    stage(WEEK);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn year_screens() {
    stage(YEAR);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn every_key_fed_recording_has_a_stage() {
    let dir = support::run::run_dir("");
    let mut fed: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| std::fs::read_to_string(p.join("run.in")).is_ok_and(|t| t.lines().any(|l| l.trim() == "feed")))
        .map(|p| p.file_name().unwrap().to_str().unwrap().to_string())
        .collect();
    fed.sort();
    let mut staged: Vec<String> = STAGES.iter().map(|(n, _)| n.to_string()).collect();
    staged.sort();
    assert_eq!(staged, fed);
    for (name, last) in STAGES {
        assert!(last <= Run::load(name).unwrap().keys.len(), "{name}");
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn each_departure_is_named_once() {
    assert_eq!(naming_faults(&the_list(), &the_unshown()), Vec::<String>::new());
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_departure_named_twice_or_not_at_all_fails() {
    let (entries, unshown) = (the_list(), the_unshown());
    let shown = format!("§ {}", hint_line_section());
    let mut both = unshown.clone();
    both.push((900, shown.clone()));
    assert!(naming_faults(&entries, &both).iter().any(|f| f.starts_with(&format!("{shown}: covers an entry"))));
    let mut twice = unshown.clone();
    twice.push((900, unshown[0].1.clone()));
    assert!(naming_faults(&entries, &twice).iter().any(|f| f.contains("named none at lines")));
    let unnamed = &unshown[1..];
    assert!(naming_faults(&entries, unnamed).iter().any(|f| f.starts_with(&format!("{}: no entry", unshown[0].1))));
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_reproduced_heading_is_no_cover() {
    assert!(cover_fault("§ Tick: F11 (a)").is_some());
    assert!(read_unshown("none\t-\t-\t-\t§ Tick: F11 (a)\twhy").is_err());
    assert!(read_unshown("none\t1\t-\t-\t§ Unicode\twhy").is_err());
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn every_entry_names_a_compared_recording() {
    for e in the_list() {
        assert!(STAGES.iter().any(|(n, _)| *n == e.recording), "line {}: {}", e.line, e.recording);
    }
}


#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_changed_cell_in_a_page_fails_the_stage() {
    let mut c = compared(VISITS_TWO);
    let page = c.pages.get_mut(&11).unwrap();
    page.text[0][0] = if page.text[0][0] == 'Ж' { 'Щ' } else { 'Ж' };
    let faults = text_faults(VISITS_TWO.0, &c.pages, &c.shown, &the_list());
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].starts_with("visits-two-78563412 dump 11 row 1 columns 1-1: recorded «"), "{faults:?}");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_changed_attribute_in_a_page_fails_the_stage() {
    let mut c = compared(VISITS_TWO);
    let page = c.pages.get_mut(&11).unwrap();
    assert_eq!(page.attrs[0][0], 0x0F);
    page.attrs[0][0] = 0x1F;
    let faults = text_faults(VISITS_TWO.0, &c.pages, &c.shown, &the_list());
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].starts_with("visits-two-78563412 dump 11 row 1 columns 1-1: recorded «") && faults[0].contains("[1F], remake «")
        && faults[0].ends_with("[0F]"), "{faults:?}");
}

type Runs = &'static [(usize, usize, u8)];

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn visits_two_page_11_has_the_recorded_colours() {
    const PINNED: [(usize, Runs); 6] = [
        (1, &[(1, 1, 0x0F), (2, 10, 0x07), (11, 39, 0x0F), (41, 74, 0x0F), (75, 78, 0x07), (79, 80, 0x0F)]),
        (2, &[(1, 33, 0x12), (34, 46, 0x1F), (47, 80, 0x12)]),
        (3, &[(1, 1, 0x12), (2, 79, 0x1F), (80, 80, 0x12)]),
        (4, &[(1, 1, 0x12), (2, 2, 0x1F), (3, 5, 0x30), (6, 29, 0x12), (30, 49, 0x1F), (50, 75, 0x12), (76, 77, 0x30), (78, 79, 0x1F),
            (80, 80, 0x12)]),
        (24, &[(1, 80, 0x12)]),
        (25, &[(1, 7, 0x0F), (8, 10, 0x74), (11, 16, 0x70), (17, 18, 0x74), (19, 25, 0x70), (26, 27, 0x74), (28, 34, 0x70),
            (35, 36, 0x74), (37, 47, 0x70), (48, 49, 0x74), (50, 60, 0x70), (61, 63, 0x74), (64, 70, 0x70), (71, 80, 0x0F)]),
    ];
    let c = compared(VISITS_TWO);
    let screen = &c.shown[&11].ru;
    for (row, runs) in PINNED {
        for &(a, b, byte) in runs {
            for col in a..=b {
                assert_eq!(attribute(screen.cell(col as u8, row as u8)), byte, "row {row} column {col}");
            }
        }
    }
}

#[test]
fn a_cell_stands_for_crts_attribute_byte() {
    let cell = |fg, bg| adapter_terminal::screen::Cell { ch: ' ', fg, bg, original_colour: false };
    assert_eq!(attribute(cell(0x84, 0)), 0x84);
    assert_eq!(attribute(cell(0x8F, 1)), 0x9F);
    assert_eq!(attribute(cell(15, 7)), 0x7F);
    assert_eq!(attribute(cell(2, 1)), 0x12);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn an_entry_over_equal_cells_is_stale() {
    let c = compared(VISITS_TWO);
    let mut list = the_list();
    let line = format!("{}\t11\t1\t1-1\t{}\tplanted", VISITS_TWO.0, a_ruling());
    list.extend(read_list(&line).unwrap());
    let faults = text_faults(VISITS_TWO.0, &c.pages, &c.shown, &list);
    let want = format!("line 1 (visits-two-78563412, {}): stale", a_ruling());
    assert!(!faults.is_empty() && faults.iter().all(|f| f.starts_with(&want)), "{faults:?}");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn an_entry_wider_than_its_dumps_differences_is_stale() {
    let c = compared(VISITS_TWO);
    let line = format!("{}\t9\t1-2\t40-40\t§ {}\tplanted", VISITS_TWO.0, hint_line_section());
    let faults = text_faults(VISITS_TWO.0, &c.pages, &c.shown, &read_list(&line).unwrap());
    assert!(faults.iter().any(|f| f.contains("its first or last row does not differ in dump 9")), "{faults:?}");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_reviews_planted_cells_fail_the_stage() {
    for (stage, dump, row, col) in [(VISITS, 13, 14, 16), (VISITS, 13, 12, 20), (VISITS, 20, 14, 30), (VISITS, 20, 17, 7)] {
        let mut c = compared(stage);
        let cell = &mut c.pages.get_mut(&dump).unwrap().text[row - 1][col - 1];
        *cell = if *cell == 'Ж' { 'Щ' } else { 'Ж' };
        let faults = text_faults(stage.0, &c.pages, &c.shown, &the_list());
        let want = format!("{} dump {dump} row {row} columns {col}-{col}: ", stage.0);
        assert!(faults.len() == 1 && faults[0].starts_with(&want), "{want}: {faults:?}");
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn an_entry_on_a_dump_not_compared_is_stale() {
    let c = compared(VISITS_TWO);
    let line = format!("{}\t10\t1\t1-1\t{}\tplanted", VISITS_TWO.0, a_ruling());
    let faults = text_faults(VISITS_TWO.0, &c.pages, &c.shown, &read_list(&line).unwrap());
    assert!(faults.iter().any(|f| f.contains("dump 10 is not compared")), "{faults:?}");
}

#[test]
fn a_box_text_that_overruns_its_frame_fails() {
    struct Long(adapter_messages::MessagesUk);
    impl Messages for Long {
        fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
            if id.0 == "str_0000_5a66" {
                return Ok("ж".repeat(240));
            }
            self.0.text(id, params)
        }
        fn param(&self, p: &Param) -> Result<String, MessageError> {
            self.0.param(p)
        }
    }
    let view = View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::msg("str_0000_5a66") };
    let draw = |m: &dyn Messages| {
        let mut canvas = adapter_terminal::draw::Canvas::default();
        canvas.show(&view, m).unwrap();
        box_faults(&canvas.screen, &view, m)
    };
    let uk = adapter_messages::MessagesUk::new().unwrap();
    assert_eq!(draw(&uk), Vec::<String>::new());
    let faults = draw(&Long(adapter_messages::MessagesUk::new().unwrap()));
    assert!(faults.iter().any(|f| f.contains("is not whole inside its frame")), "{faults:?}");
}

#[test]
fn a_phone_window_wider_than_the_screen_fails() {
    struct Long(adapter_messages::MessagesUk, usize);
    impl Messages for Long {
        fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
            if id.0 == "ds_1110" {
                return Ok("Ж".repeat(self.1));
            }
            self.0.text(id, params)
        }
        fn param(&self, p: &Param) -> Result<String, MessageError> {
            self.0.param(p)
        }
    }
    let view = View::Phone { surname: MessageId("ds_1110"), number: [1, 2, 3, 4, 5, 6, 7] };
    let draw = |n: usize| {
        let m = Long(adapter_messages::MessagesUk::new().unwrap(), n);
        let mut canvas = adapter_terminal::draw::Canvas::default();
        canvas.show(&view, &m).unwrap();
        phone_faults(&canvas.screen, &view, &m)
    };
    assert_eq!(draw(10), Vec::<String>::new());
    assert!(draw(60).iter().any(|f| f.contains("runs to column")), "{:?}", draw(60));
}

#[test]
fn a_phone_window_with_a_broken_frame_or_line_fails() {
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let view = View::Phone { surname: MessageId("ds_1110"), number: [1, 2, 3, 4, 5, 6, 7] };
    let mut canvas = adapter_terminal::draw::Canvas::default();
    canvas.show(&view, &uk).unwrap();
    assert_eq!(phone_faults(&canvas.screen, &view, &uk), Vec::<String>::new());
    for ((col, row), want) in [((25, 13), "corner at column 25, row 13"), ((25, 16), "edge at column 25, row 16"), ((30, 14), "is not whole on its row")] {
        let mut screen = canvas.screen.clone();
        screen.put_cell((row - 1) * 80 + col, 'x', 7);
        let faults = phone_faults(&screen, &view, &uk);
        assert!(faults.len() == 1 && faults[0].contains(want), "{want}: {faults:?}");
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_stage_checks_an_open_box() {
    let mut c = compared(VISITS_TWO);
    let dump = *c.pages.keys().find(|k| c.shown[k].open_box.is_some()).unwrap();
    assert_eq!(ukrainian_faults(VISITS_TWO.0, &c.pages, &c.shown).len(), 0);
    let s = c.shown.get_mut(&dump).unwrap();
    for col in 0..80 {
        s.uk.put_cell(15 * 80 + col + 1, 'x', 7);
    }
    let faults = ukrainian_faults(VISITS_TWO.0, &c.pages, &c.shown);
    assert!(faults.iter().any(|f| f.contains(&format!("dump {dump}: the box")) && f.contains("edge")), "{faults:?}");
}


fn an_open_issue() -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tracker/issues");
    let open = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).map(|e| e.unwrap().path()).find(|p| {
        let text = std::fs::read_to_string(p).unwrap_or_default();
        p.file_name().unwrap().to_str().unwrap().starts_with("KOM-") && text.lines().any(|l| l.starts_with("- **Status:**") && !l.contains("Done"))
    });
    open.unwrap().file_stem().unwrap().to_str().unwrap().to_string()
}

fn a_done_issue() -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tracker/issues");
    let done = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).map(|e| e.unwrap().path()).find(|p| {
        let text = std::fs::read_to_string(p).unwrap_or_default();
        p.file_name().unwrap().to_str().unwrap().starts_with("KOM-") && text.lines().any(|l| l.starts_with("- **Status:**") && l.contains("Done"))
    });
    done.unwrap().file_stem().unwrap().to_str().unwrap().to_string()
}

fn a_ruling() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tracker/rulings.md");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines().find_map(|l| l.strip_prefix("## ")?.split_once(" — ").map(|(r, _)| r.to_string())).expect("a ruling heading")
}

fn hint_line_section() -> String {
    departure_sections().into_iter().find(|h| h.starts_with("Hint line")).expect("the hint line's departure section")
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn each_kind_of_cover_resolves() {
    for cover in [a_ruling(), format!("§ {}", departure_sections()[0]), an_open_issue()] {
        assert_eq!(cover_fault(&cover), None, "{cover}");
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_cover_that_does_not_resolve_is_refused() {
    for cover in [format!("R{}", u32::MAX), "§ No such section".into(), a_done_issue(), format!("KOM-{}", u32::MAX), "Session 1".into()] {
        assert!(cover_fault(&cover).is_some(), "{cover}");
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_malformed_line_is_refused() {
    let r = a_ruling();
    for line in [format!("a\t1\t1\t1-1\t{r}"), format!("a\tx\t1\t1-1\t{r}\tn"), format!("a\t1\t26\t1-1\t{r}\tn"), format!("a\t1\t1\t5-4\t{r}\tn"), format!("a\t1\t1\t1-81\t{r}\tn")] {
        assert!(read_list(&line).is_err(), "{line:?}");
    }
    let e = &read_list(&format!("a\t3,5-6\t2-3\t4-9\t{r}\tnote")).unwrap()[0];
    assert_eq!((e.dumps.clone(), e.rows.clone(), e.cols.clone()), (vec![3, 5, 6], 2..=3, 4..=9));
}

const MONEY_ROWS: [&str; 8] = ["str_0db6_0ad2", "str_0db6_0ad5", "str_0db6_0ad8", "str_0db6_0afb", "str_0db6_0b02", "str_0db6_0b0b",
    "str_0db6_0b10", "str_0db6_0b16"];

fn part(rows: &[&str]) -> String {
    let money: Vec<String> = MONEY_ROWS.iter().map(|id| format!("{id}\t0DB6:0000\tу\tc\ts")).collect();
    let mut lines = vec!["id\taddr\tuk\tcontext\tspeaker".to_string()];
    lines.extend(money);
    lines.extend(rows.iter().map(|r| r.to_string()));
    lines.join("\n")
}

fn ru(rows: &[&str]) -> String {
    let mut lines = vec!["id\tru".to_string()];
    lines.extend(MONEY_ROWS.iter().map(|id| format!("{id}\tр")));
    lines.extend(rows.iter().map(|r| r.to_string()));
    lines.join("\n")
}

#[test]
fn the_russian_rows_refuse_what_messages_uk_refuses() {
    let row = "a\t0000:0001\tук\tc\ts";
    let (valid, valid_ru) = (part(&[row]), ru(&["a\tру"]));
    assert_eq!(load_russian(&[("p", &valid)], &valid_ru).unwrap()["a"], "ру");
    assert!(adapter_messages::MessagesUk::from_parts(&[("p", &valid)]).is_ok());
    let no_money = format!("id\taddr\tuk\tcontext\tspeaker\n{row}");
    for (text, why) in [
        (valid.replacen("id\taddr", "x\taddr", 1), "header"),
        (part(&["a\t0000:0001\tук"]), "fields"),
        (part(&["a\t0000:0001\tук\tc\ts\textra"]), "fields"),
        (part(&[row, row]), "duplicate id"),
        (part(&["a\\q\t0000:0001\tук\tc\ts"]), "escape"),
        (part(&["a\t0000:0001\tу\\xZZ\tc\ts"]), "escape"),
        (no_money, "missing money row"),
    ] {
        let err = load_russian(&[("p", &text)], &valid_ru).unwrap_err();
        assert!(err.contains(why), "{text:?}: {err}");
        assert!(adapter_messages::MessagesUk::from_parts(&[("p", &text)]).is_err(), "MessagesUk takes {text:?}");
    }
}

fn remake(rows: &[&str]) -> String {
    let mut lines = vec!["id\taddr\tuk\tcontext\tspeaker".to_string()];
    lines.extend(rows.iter().map(|r| r.to_string()));
    lines.join("\n")
}

#[test]
fn the_russian_rows_refuse_a_bad_ru_tsv() {
    let (text, rmk) = (part(&["a\t0000:0001\tук\tc\ts"]), remake(&["rmk_hint_line\t-\tук\tc\ts"]));
    let parts = [("p", text.as_str()), ("remake.tsv", rmk.as_str())];
    assert!(adapter_messages::MessagesUk::from_parts(&parts).is_ok());
    let rows = load_russian(&parts, &ru(&["a\tру"])).unwrap();
    assert_eq!((rows["a"].as_str(), rows["rmk_hint_line"].as_str()), ("ру", "-"));
    for (ru_text, why) in [
        (ru(&["a\tру"]).replacen("id\tru", "id\taddr\tru", 1), "ru.tsv line 1: missing or wrong header"),
        (ru(&["a\tру\tx"]), "ru.tsv line 10: row has 3 fields, want 2"),
        (ru(&["a\tру", "a\tру"]), "ru.tsv: 10 rows, want 9"),
        (ru(&["a\tру", "rmk_hint_line\t-"]), "ru.tsv: 10 rows, want 9"),
        (ru(&[]), "ru.tsv: 8 rows, want 9"),
        (ru(&["a\tр\\xZZ"]), "ru.tsv line 10: bad \\x escape"),
    ] {
        let err = load_russian(&parts, &ru_text).unwrap_err();
        assert!(err.contains(why), "{why}: {err}");
    }
}

#[test]
fn the_russian_rows_refuse_rows_out_of_order() {
    let text = part(&["a\t0000:0001\tук\tc\ts", "b\t0000:0002\tук\tc\ts"]);
    assert!(load_russian(&[("p", &text)], &ru(&["a\tру", "b\tру"])).is_ok());
    let err = load_russian(&[("p", &text)], &ru(&["b\tру", "a\tру"])).unwrap_err();
    assert!(err.contains("ru.tsv line 10: id \"b\", want \"a\""), "{err}");
}

#[test]
fn the_russian_rows_refuse_a_remake_row_in_a_listing_part() {
    let text = part(&["a\t0000:0001\tук\tc\ts", "rmk_hint_line\t-\tук\tc\ts"]);
    let err = load_russian(&[("p", &text)], &ru(&["a\tру"])).unwrap_err();
    assert!(err.contains("p: rmk_hint_line is a remake-only id outside remake.tsv"), "{err}");
}

#[test]
fn the_russian_rows_refuse_a_listing_row_in_remake_tsv() {
    let (text, rmk) = (part(&[]), remake(&["a\t0000:0001\tук\tc\ts"]));
    let err = load_russian(&[("p", &text), ("remake.tsv", &rmk)], &ru(&["a\tру"])).unwrap_err();
    assert!(err.contains("remake.tsv: a is not a remake-only id"), "{err}");
}


#[test]
fn the_page_reads_every_cp866_glyph() {
    let mut page = vec![0u8; 4000];
    for (i, b) in [0x00u8, 0x18, 0x1A, 0x7F, 0xB0, 0x9F].into_iter().enumerate() {
        page[2 * i] = b;
    }
    let text: String = page_text(&page)[0][..6].iter().collect();
    assert_eq!(text, " ↑→⌂░Я");
}


fn money(x: i32) -> String {
    RussianRows.param(&Param::Money(format_money(Real48::from_i32(x), true).unwrap())).unwrap()
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn russian_rows_print_money_as_the_original() {
    let ru = |id: &str| russian_row(id).unwrap_or_else(|| panic!("ru.tsv has no row {id}"));
    let unit = |n: &str, ending: &str| format!("{n}{}{}", ru("str_0db6_0afb"), ru(ending)).trim().to_string();
    assert_eq!(money(1).trim(), unit("1", "str_0db6_0ad2"));
    assert_eq!(money(11).trim(), unit("11", "str_0db6_0ad2"));
    assert_eq!(money(12).trim(), unit("12", "str_0db6_0ad5"));
    assert_eq!(money(15).trim(), unit("15", "str_0db6_0ad8"));
    assert!(money(2_000_000).trim_end().ends_with(&format!(" млн{}", ru("str_0db6_0b02"))), "{}", money(2_000_000));
    assert_eq!(RussianRows.text(app::ports::MONEY_ENDING, &[Param::Int(13)]), Ok(ru("str_0db6_0ad5")));
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn russian_rows_append_parameters_after_the_row() {
    let id = MessageId("str_0000_5a66");
    let row = RussianRows.text(id, &[]).unwrap();
    assert_eq!(RussianRows.text(id, &[Param::Int(7), Param::Text("x".into())]), Ok(format!("{row}7x")));
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn russian_rows_answer_an_unknown_id_as_messages_uk_does() {
    let id = MessageId("test_unknown_row");
    assert_eq!(RussianRows.text(id, &[]), Err(MessageError::UnknownId(id)));
    assert_eq!(adapter_messages::MessagesUk::new().unwrap().text(id, &[]), Err(MessageError::UnknownId(id)));
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn russian_rows_unescape_a_cell_as_messages_uk_does() {
    assert_eq!(RussianRows.text(MessageId("str_0ab6_1a6a"), &[]), Ok("\t".into()));
    assert_eq!(unescape(r"a\\b\x0bc\n"), Ok("a\\b\u{b}c\n".into()));
}

#[test]
fn russian_rows_refuse_an_escape_the_reader_refuses() {
    for bad in [r"\q", r"\x4", r"\xZZ", "a\\"] {
        assert!(unescape(bad).is_err(), "{bad:?}");
    }
}
