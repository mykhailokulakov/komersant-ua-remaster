//! KOM-100 / MS1 tests. Catalogue is read through `tools/catalogue` as the independent oracle.
use adapter_messages::{money_ending_index, MessagesUk};
use app::ports::{MessageError, MessageId, Messages, Param, MONEY_ENDING};
use std::path::Path;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}
/// The listing parts and the remake-only part (KOM-210).
fn rows() -> Vec<catalogue::Entry> {
    let dir = root().join("spec/catalogue");
    [catalogue::load(&dir).unwrap(), catalogue::load_remake(&dir).unwrap()].concat()
}
fn uk() -> MessagesUk {
    MessagesUk::new().unwrap()
}
/// The rows `MessagesUk` requires at load: the money endings and the other `FormatMoney` rows.
const MONEY_ROWS: [&str; 8] =
    ["str_0db6_0ad2", "str_0db6_0ad5", "str_0db6_0ad8", "str_0db6_0afb", "str_0db6_0b02", "str_0db6_0b0b", "str_0db6_0b10", "str_0db6_0b16"];

fn leak(s: &str) -> MessageId {
    MessageId(Box::leak(s.to_string().into_boxed_str()))
}

#[test]
fn all_721_ids_load_and_resolve() {
    let (m, rows) = (uk(), rows());
    assert_eq!((m.len(), rows.len()), (721, 721));
    for r in &rows {
        assert!(m.contains(&r.id), "{}", r.id);
        assert!(m.text(leak(&r.id), &[]).is_ok());
    }
}

#[test]
fn every_id_returns_its_uk_cell_unescaped() {
    let m = uk();
    for r in rows() {
        assert_eq!(m.text(leak(&r.id), &[]).unwrap(), r.uk, "{}", r.id);
    }
    // a row whose cell is an escape, a '%' row, and the two intentionally empty rows
    assert_eq!(m.text(MessageId("str_0db6_2b51"), &[]).unwrap(), "\x0f");
    assert_eq!(m.text(MessageId("str_05d0_0eff"), &[]).unwrap(), "%");
    assert_eq!(m.text(MessageId("str_0000_1a61"), &[]).unwrap(), "");
    assert_eq!(m.text(MessageId("str_0ab6_084c"), &[]).unwrap(), "");
    assert_eq!(m.text(MessageId("ds_0002"), &[]).unwrap(), "Новим роком!"); // R27
}

#[test]
fn parameters_follow_the_fragment_in_order() {
    let m = uk();
    let frame = MessageId("str_0000_1e65"); // «Банку»
    let base = m.text(frame, &[]).unwrap();
    assert_eq!(m.text(frame, &[Param::Int(5)]).unwrap(), format!("{base}5"));
    assert_eq!(m.text(frame, &[Param::Int(-7), Param::Text("x".into())]).unwrap(), format!("{base}-7x"));
}

#[test]
fn unknown_id_is_an_error_not_a_panic() {
    let m = uk();
    for id in ["nope", "", "str_ffff_ffff"] {
        assert_eq!(m.text(MessageId(id), &[]), Err(MessageError::UnknownId(MessageId(id))));
    }
}

#[test]
fn credit_rows_equal_the_russian_source() {
    let m = uk();
    for id in ["str_0000_5a14", "str_0ab6_0c4b", "str_0ab6_0c55", "str_0ab6_1b0c", "str_0ab6_1b2e"] {
        let r = rows().into_iter().find(|r| r.id == id).unwrap();
        assert_eq!(m.text(leak(id), &[]).unwrap(), r.ru, "{id}");
    }
    // R32: the city the Ukrainian way, everything else and the width unchanged
    for (id, from, to) in [("str_0000_5a28", "Kiev", "Kyiv"), ("str_0ab6_1b1c", "КИЕВ", "КИЇВ"), ("str_0db6_6014", "Kiev", "Kyiv")] {
        let r = rows().into_iter().find(|r| r.id == id).unwrap();
        assert_eq!(m.text(leak(id), &[]).unwrap(), r.ru.replace(from, to), "{id}");
    }
}

#[test]
fn money_word_follows_ukrainian_agreement_r27() {
    let m = uk();
    let word = |n: i64| {
        let e = m.text(MONEY_ENDING, &[Param::Int(n)]).unwrap();
        format!("{}{}", m.text(MessageId("str_0db6_0afb"), &[]).unwrap().trim_start(), e.trim_end())
    };
    for (n, w) in [(1, "гривня"), (2, "гривні"), (3, "гривні"), (4, "гривні"), (13, "гривень"), (24, "гривні"), (5, "гривень"), (11, "гривень"), (12, "гривень"), (14, "гривень"),
        (21, "гривня"), (22, "гривні"), (25, "гривень"), (111, "гривень"), (112, "гривень"), (0, "гривень"), (-1, "гривня")] {
        assert_eq!(word(n), w, "{n}");
        assert!(money_ending_index(n) < 3);
    }
    assert_eq!(m.text(MONEY_ENDING, &[]).unwrap(), "ня "); // no number: the row itself
    assert_eq!(m.text(MessageId("str_0db6_0b02"), &[]).unwrap(), " гривень"); // short unit
}

#[test]
fn malformed_catalogue_fails_loudly_with_file_and_line() {
    let h = "id\taddr\tru\tuk\tcontext\tspeaker\n";
    let bad_fields = format!("{h}a\tb\tc\n");
    let bad_header = "x\ty\n".to_string();
    let dup = format!("{h}a\t0\tr\tu\tc\ts\na\t0\tr\tu\tc\ts\n");
    for (t, line) in [(bad_fields, "part1.tsv:2"), (bad_header, "part1.tsv:1"), (dup, "part1.tsv:3")] {
        let e = MessagesUk::from_parts(&[("part1.tsv", &t)]).err().unwrap();
        assert!(e.0.contains(line), "{e:?}");
    }
}

#[test]
fn malformed_escapes_are_load_errors_with_file_and_line() {
    let h = "id\taddr\tru\tuk\tcontext\tspeaker\n";
    for bad in ["\\x", "\\x1", "\\xzz", "\\x+f", "\\q", "a\\"] {
        let t = format!("{h}a\t0\tr\t{bad}\tc\ts\n");
        let e = MessagesUk::from_parts(&[("p.tsv", &t)]).err().unwrap();
        assert!(e.0.starts_with("p.tsv:2:"), "{bad}: {e:?}");
    }
    let bad_id = format!("{h}\\q\t0\tr\tu\tc\ts\n");
    assert!(MessagesUk::from_parts(&[("p.tsv", &bad_id)]).is_err());
}

#[test]
fn every_escape_decodes_in_a_synthetic_cell() {
    let ids = MONEY_ROWS.map(|i| format!("{i}\t0\tr\tu\tc\ts\n"));
    let t = format!("id\taddr\tru\tuk\tcontext\tspeaker\n{}x\t0\tr\t\\x0f\\t\\n\\r\\\\\\x41\tc\ts\n", ids.concat());
    let m = MessagesUk::from_parts(&[("p.tsv", &t)]).unwrap();
    assert_eq!(m.text(MessageId("x"), &[]).unwrap(), "\x0f\t\n\r\\A");
}

#[test]
fn missing_ending_rows_are_a_load_error() {
    let t = "id\taddr\tru\tuk\tcontext\tspeaker\nx\t0\tr\tu\tc\ts\n";
    let e = MessagesUk::from_parts(&[("p.tsv", t)]).err().unwrap();
    assert!(e.0.contains("str_0db6_0ad2"), "{e:?}");
}

/// Reserved prefix for ids that a test uses on purpose because no catalogue has them (a fake's `UnknownId` rejection
/// test, R28). The scan below skips them; no real id starts with it (catalogue ids are `str_`, `ds_` and the like).
const DELIBERATELY_UNKNOWN: &str = "test_unknown_";

/// Every `MessageId("...")` literal in remake/ must be in the catalogue, except the reserved test prefix.
/// The ids of `MessageId("…")` and of the use cases' `view("…", …)` helper (KOM-128 r1 SPEC 4).
fn missing_ids(source: &str, m: &MessagesUk) -> Vec<String> {
    ["MessageId(\"", "view(\""].iter().flat_map(|open| source.split(open).skip(1))
        .filter_map(|r| r.split('"').next())
        .filter(|id| !id.starts_with(DELIBERATELY_UNKNOWN))
        .filter(|id| !m.contains(id)).map(String::from).collect()
}

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The exemption covers the reserved prefix only: an unknown id without it, or with it but not at the start, is still caught.
#[test]
fn scanner_exempts_only_the_reserved_prefix() {
    let src = "MessageId(\"test_unknown_row\") MessageId(\"no_such_row\") MessageId(\"x_test_unknown_row\")";
    assert_eq!(missing_ids(src, &uk()), vec!["no_such_row", "x_test_unknown_row"]);
    assert!(!uk().contains("test_unknown_row"));
}

#[test]
fn scanner_sees_an_id_passed_to_view() {
    assert_eq!(missing_ids("view(\"str_0000_1dc7\", vec![]) view(\"zzz_view\", vec![])", &uk()), vec!["zzz_view"]);
}

#[test]
fn scanner_sees_a_missing_constant() {
    assert_eq!(missing_ids("MessageId(\"str_0000_0000\") MessageId(\"zzz\")", &uk()), vec!["zzz"]);
}

#[test]
fn every_message_id_constant_in_remake_is_in_the_catalogue() {
    let (m, mut files) = (uk(), vec![]);
    rust_files(&root().join("remake"), &mut files);
    let me = root().join("remake/adapter-messages/tests/catalogue.rs").canonicalize().unwrap();
    for f in files.iter().filter(|f| f.canonicalize().unwrap() != me) {
        let bad = missing_ids(&std::fs::read_to_string(f).unwrap(), &m);
        assert!(bad.is_empty(), "{}: {bad:?}", f.display());
    }
}

/// KOM-211 (coordinator, R31, after R40): the uk racetrack label has one blank before «1:»; the Russian row keeps the original's two.
#[test]
fn the_racetrack_label_has_one_blank_before_the_odds() {
    assert_eq!(uk().text(MessageId("str_0db6_20d7"), &[]).unwrap(), " ставка 1:");
    let row = rows().into_iter().find(|r| r.id == "str_0db6_20d7").unwrap();
    assert_eq!(row.ru, " ставка  1:");
}

/// KOM-331 (R66 item 2): the uk oil unit has no comma and one blank, « за барель», as the land line's « за акр»; the Russian
/// row keeps the original's «,  за баррель» (0000:323E).
#[test]
fn the_oil_unit_reads_like_the_land_unit() {
    assert_eq!(uk().text(MessageId("str_0000_323e"), &[]).unwrap(), " за барель");
    let row = rows().into_iter().find(|r| r.id == "str_0000_323e").unwrap();
    assert_eq!(row.ru, ",  за баррель");
}
