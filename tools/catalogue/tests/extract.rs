use catalogue::{
    check, complete, cp866, ds_caps, ds_tables, extract, glossary, inline_literals, lint, load,
    load_parts, merge, note_problems, parse, render, render_parts, split, uncovered_ds_text,
    CatalogueError, Entry, GlossaryRow, Parts, DS_BASE, NON_TEXT_DS, PART_NAMES,
    SET_ROUTINE_OFFSETS, SCREEN_IMAGE_FILE, write_screen_image, screen_image_problems,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fresh() -> Vec<Entry> {
    extract(&root()).expect("extract (needs tools/regen.sh to have run)")
}

/// A scratch directory removed on drop, also when the test fails.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir =
            std::env::temp_dir().join(format!("catalogue-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn e(id: &str, ru: &str) -> Entry {
    Entry {
        id: id.into(),
        addr: format!("addr-{id}"),
        ru: ru.into(),
        uk: String::new(),
        context: "ctx".into(),
        speaker: String::new(),
    }
}

fn ids(parts: &Parts) -> Vec<Vec<&str>> {
    parts
        .iter()
        .map(|p| p.iter().map(|r| r.id.as_str()).collect())
        .collect()
}

/// Bytes `mov di,target / push cs / push di` followed by `follow`, written at `at`.
fn site(img: &mut [u8], at: usize, target: u16, follow: &[u8]) {
    img[at] = 0xbf;
    img[at + 1..at + 3].copy_from_slice(&target.to_le_bytes());
    img[at + 3..at + 5].copy_from_slice(&[0x0e, 0x57]);
    img[at + 5..at + 5 + follow.len()].copy_from_slice(follow);
}

fn literal(img: &mut [u8], at: usize, text: &[u8]) {
    img[at] = text.len() as u8;
    img[at + 1..at + 1 + text.len()].copy_from_slice(text);
}

fn found(img: &[u8], procs: &[usize]) -> Vec<usize> {
    inline_literals(img, 0, 0, img.len() - 1, procs)
        .iter()
        .map(|l| l.0)
        .collect()
}

#[test]
fn finds_a_literal_and_drops_false_matches() {
    // 0000: mov di,0x000a / push cs / push di ; literal "ab" at offset 10 (segment 0, so linear = offset)
    let mut img = vec![0u8; 32];
    site(&mut img, 0, 10, &[]);
    literal(&mut img, 10, b"ab");
    assert_eq!(inline_literals(&img, 0, 0, 31, &[]), vec![(10, vec![0])]);
    // a procedure start inside the literal makes it a false match
    assert!(inline_literals(&img, 0, 0, 31, &[11]).is_empty());
    // a reference outside the segment is not a literal
    img[1] = 0x40;
    assert!(inline_literals(&img, 0, 0, 31, &[]).is_empty());
}

#[test]
fn a_set_operand_of_any_system_set_routine_is_not_text_but_other_calls_keep_their_literal() {
    let call = |off: u16, seg: u8| [0x9a, off as u8, (off >> 8) as u8, 0x62, seg];
    for off in SET_ROUTINE_OFFSETS {
        let mut img = vec![0u8; 64];
        site(&mut img, 0, 40, &call(off, 0x14));
        literal(&mut img, 40, b"set");
        site(&mut img, 16, 50, &call(off, 0x15)); // not the System segment
        literal(&mut img, 50, b"txt");
        assert_eq!(found(&img, &[]), vec![50], "routine {off:04x}");
        // used as a set at one site and read as a string at another (pooled constant): still a set
        site(&mut img, 24, 40, &[]);
        assert_eq!(found(&img, &[]), vec![50]);
    }
    // SetLoad pushes a length word between the operand and the call
    let mut img = vec![0u8; 64];
    let mut follow = vec![0xb8, 2, 0, 0x50];
    follow.extend(call(0x0530, 0x14));
    site(&mut img, 0, 40, &follow);
    literal(&mut img, 40, b"set");
    assert!(found(&img, &[]).is_empty());
}

#[test]
fn walk_skips_zero_runs_and_nested_literals_and_the_data_region() {
    let mut img = vec![0u8; 0x400];
    site(&mut img, 0, 0x40, &[]);
    literal(&mut img, 0x40, b"abcd");
    // a reference into the middle of that literal: never reached by the walk
    site(&mut img, 8, 0x42, &[]);
    // a literal right after a run of zeros is reached, an empty one inside the run is not
    site(&mut img, 16, 0x60, &[]);
    site(&mut img, 24, 0x70, &[]);
    literal(&mut img, 0x70, b"x");
    assert_eq!(found(&img, &[]), vec![0x40, 0x70]);
    // 0AB6: references past DATA_FROM (0x205b) are the screen image, not code
    let mut big = vec![0u8; 0xab60 + 0x2200];
    site(&mut big, 0xab60, 0x2000, &[]);
    literal(&mut big, 0xab60 + 0x2000, b"in");
    site(&mut big, 0xab68, 0x2070, &[]);
    literal(&mut big, 0xab60 + 0x2070, b"out");
    let lits = inline_literals(&big, 0xab6, 0xab60, 0xab60 + 0x2100, &[]);
    assert_eq!(
        lits.iter().map(|l| l.0).collect::<Vec<_>>(),
        vec![0xab60 + 0x2000]
    );
}

#[test]
fn tsv_round_trips_tabs_newlines_backslashes_control_bytes_and_edge_spaces() {
    let ru = " a\tb\nc\\d \u{0}\u{1c}\u{7f}x\\x41 ";
    let entry = Entry {
        id: "x".into(),
        addr: "DS:0000".into(),
        ru: ru.into(),
        uk: String::new(),
        context: "p".into(),
        speaker: String::new(),
    };
    let parts = render(std::slice::from_ref(&entry));
    assert!(
        parts[0].contains("\\x7f")
            && !parts[0].contains('\u{1c}')
            && !parts[0].contains('\u{0}')
            && parts[0].contains("\\x1c"),
        "{:?}",
        parts[0]
    );
    assert_eq!(parse(&parts[0]).unwrap(), vec![entry]);
    assert!(parse("bad header\n").is_err());
    let CatalogueError::Tsv { line, .. } =
        parse(&format!("{}\nonly\tthree\tfields\n", catalogue::HEADER)).unwrap_err()
    else {
        panic!()
    };
    assert_eq!(line, 2);
}

/// Operands of `mov di,X / push cs / push di / lcall System.Set*` in a listing of `tools/annotate.py` (a Python
/// disassembler, so independent of this crate), as `str_SEG_X` ids.
fn set_operands(seg: &str, asm: &str) -> BTreeSet<String> {
    let lines: Vec<&str> = asm.lines().collect();
    let mut out = BTreeSet::new();
    for (k, w) in lines.windows(3).enumerate() {
        let operand = w[0]
            .split_once("mov di, 0x")
            .map(|x| x.1.split_whitespace().next().unwrap());
        let call = |i: usize| {
            lines
                .get(k + i)
                .is_some_and(|l| l.contains("lcall System.Set"))
        };
        // the call follows directly, or after SetLoad's `mov ax,N / push ax`
        let length_word = lines.get(k + 3).is_some_and(|l| l.contains("mov ax, "))
            && lines.get(k + 4).is_some_and(|l| l.ends_with("push ax"));
        if let (Some(x), true, true, true) = (
            operand,
            w[1].ends_with("push cs"),
            w[2].ends_with("push di"),
            call(3) || (length_word && call(5)),
        ) {
            out.insert(format!(
                "str_{seg}_{:04x}",
                usize::from_str_radix(x, 16).unwrap()
            ));
        }
    }
    out
}

/// Expected values come from the Python listing (`tools/annotate.py`), not from this crate; its `str_` rule is not the
/// oracle for set operands, the `lcall System.Set*` lines are (R12, R16).
#[test]
fn text_literals_of_the_listings_are_in_the_catalogue_and_set_operands_are_not() {
    let all = fresh();
    let (mut listed, mut dropped) = (0, 0);
    for seg in ["0000", "05d0", "0ab6", "0db6", "13f2"] {
        let asm = fs::read_to_string(root().join(format!("re/asm/{seg}.asm")))
            .expect("re/asm (run tools/regen.sh)");
        let operands = set_operands(seg, &asm);
        // annotate.py labels a literal used as a Set* operand `set_`, never `str_` (R12, R16, KOM-44)
        let labelled: BTreeSet<String> = asm
            .lines()
            .filter_map(|l| l.split_once("  set_").map(|x| x.1))
            .map(|r| format!("str_{seg}_{}", r.split(':').next().unwrap()))
            .collect();
        // a literal that swallows a procedure start (KOM-36) stays instructions in the listing: labelled is a subset
        assert!(
            labelled.is_subset(&operands),
            "{seg}: set_ label without an lcall System.Set*"
        );
        for id in &operands {
            assert!(
                !all.iter().any(|e| &e.id == id),
                "{id} is a System.Set* operand, not text"
            );
        }
        dropped += labelled.len();
        for line in asm.lines() {
            let Some(rest) = line.split_once("  str_").map(|x| x.1) else {
                continue;
            };
            let off = rest.split(':').next().unwrap();
            let id = format!("str_{seg}_{off}");
            let found = all.iter().find(|e| e.id == id);
            assert!(
                !operands.contains(&id),
                "{id} is a System.Set* operand listed as text"
            );
            let ru = rest
                .split_once(": db \"")
                .unwrap()
                .1
                .strip_suffix('"')
                .unwrap();
            let entry = found.unwrap_or_else(|| panic!("{id} missing"));
            assert_eq!(entry.ru, ru);
            assert_eq!(entry.addr, format!("{seg}:{off}").to_uppercase()); // R13
            assert!(!entry.context.is_empty(), "{id} has no procedure context");
            listed += 1;
        }
    }
    assert_eq!(
        dropped, 24,
        "R12 names 22 SetIn operands, R16 adds the 2 SetLoad ones"
    );
    assert_eq!(
        all.iter().filter(|e| e.id.starts_with("str_")).count(),
        listed
    );
    assert_eq!(
        listed, 498,
        "R12, R16: TR1 counts the literals used as text"
    );
}

/// The spec's per-entry dump is parsed here independently of the extractor; its string entries must equal the image
/// bytes and the extractor's DS entries, in both directions (KOM-39's gap for the string tables).
#[test]
fn ds_string_tables_match_the_spec_dump_and_the_image() {
    let image = fs::read(root().join("re/image.bin")).expect("re/image.bin (run tools/regen.sh)");
    let spec = fs::read_to_string(root().join("spec/ds-typed-constants.md")).unwrap();
    let mut dump: BTreeMap<usize, String> = BTreeMap::new();
    for line in spec.lines() {
        let Some(r) = line
            .strip_prefix("  - `[")
            .and_then(|r| r.split_once("]` `DS:"))
            .map(|x| x.1)
        else {
            continue;
        };
        let off = usize::from_str_radix(&r[..4], 16).unwrap();
        let Some((len, text)) = r[4..].strip_prefix("` (").and_then(|r| r.split_once(") `")) else {
            continue;
        };
        let (len, text) = (
            len.parse::<usize>().unwrap(),
            text.strip_suffix('`').unwrap(),
        );
        assert_eq!(
            image[DS_BASE + off] as usize,
            len,
            "length byte at DS:{off:04x}"
        );
        assert_eq!(
            cp866(&image[DS_BASE + off + 1..DS_BASE + off + 1 + len]),
            text,
            "text at DS:{off:04x}"
        );
        if len > 0 {
            dump.insert(off, text.to_string());
        }
    }
    // the credit rows are encoded, not Pascal strings; they are checked in their own test
    let credit = ["ds_0354", "ds_0367", "ds_037a", "ds_038d"];
    let ds: BTreeMap<usize, String> = fresh()
        .into_iter()
        .filter(|e| e.id.starts_with("ds_") && !credit.contains(&e.id.as_str()))
        .map(|e| (usize::from_str_radix(&e.addr[3..], 16).unwrap(), e.ru))
        .collect();
    assert_eq!(ds, dump);
    assert!(ds.len() > 150);
}

#[test]
fn author_credit_rows_are_decoded_and_verbatim_except_the_label() {
    let all = fresh();
    let row = |id: &str| {
        all.iter()
            .find(|e| e.id == id)
            .unwrap_or_else(|| panic!("{id} missing"))
    };
    // decoded text as the issue and spec section 16 give it
    let want = [
        ("ds_0354", "       Автор       "),
        ("ds_0367", "   Харченко В.А.   "),
        ("ds_037a", "  тел.  443-01-54  "),
        ("ds_038d", "    КИЕВ   1991    "),
    ];
    for (id, text) in want {
        assert_eq!(row(id).ru, text);
        assert_eq!(row(id).addr, format!("DS:{}", id[3..].to_uppercase()));
    }
    // verbatim: uk is the Russian, unaltered; the label «Автор» belongs to the credit screen and is translated
    for id in [
        "ds_0367", "ds_037a", "ds_0108", "ds_010f", "ds_0116",
    ] {
        assert_eq!(row(id).uk, row(id).ru, "{id}");
    }
    // R32: the Ukrainian writes the city «КИЇВ», the width unchanged
    assert_eq!(row("ds_038d").uk, "    КИЇВ   1991    ");
    assert_eq!(row("ds_0354").uk, "");
    // check refuses an edited verbatim row
    let mut edited = all.clone();
    edited.iter_mut().find(|e| e.id == "ds_0367").unwrap().uk = "Харченко".into();
    let problems = check(&all, &edited);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("ds_0367") && problems[0].contains("verbatim"));
}

#[test]
fn ds_context_names_only_procedures_and_units() {
    for e in fresh().iter().filter(|e| e.id.starts_with("ds_")) {
        let ctx = e.context.split(" (").next().unwrap();
        for t in ctx.split(", ").filter(|t| !t.is_empty()) {
            let unit = t.split('.').next().unwrap();
            assert!(
                unit == "MAIN" || unit.starts_with('U') && unit.len() == 5,
                "{}: junk token {t:?} in {:?}",
                e.id,
                e.context
            );
        }
    }
}

#[test]
fn spec_errors_name_their_line_and_do_not_panic() {
    let spec = "# t\n\n## 1. x\n- **DS offset:** `DS:0010`\n- **Element:** string[x] (stride 4); **count:** 2.\n";
    assert_eq!(
        ds_tables(spec).unwrap_err(),
        CatalogueError::Spec {
            line: 5,
            message: "no number in \"x] (stride 4); **count:** 2.\"".into()
        }
    );
    let spec = "## 1. x\n- **DS offset:** `DS:zzzz`\n";
    assert!(matches!(
        ds_tables(spec),
        Err(CatalogueError::Spec { line: 2, .. })
    ));
}

/// A repository root of a few synthetic bytes: segment 0000 with one procedure, and one DS string table.
fn synthetic_root(dir: &Path) {
    let mut img = vec![0u8; DS_BASE + 0x100];
    site(&mut img, 0x30, 0x50, &[]); // inside proc 0x20..0x60
    site(&mut img, 0x38, 0x50, &[]); // the same procedure again: named once
    site(&mut img, 0x68, 0x50, &[]); // a second procedure
    literal(&mut img, 0x50, b"hello");
    literal(&mut img, DS_BASE + 0x10, b"ab");
    literal(&mut img, DS_BASE + 0x14, b"cd");
    fs::create_dir_all(dir.join("re")).unwrap();
    fs::create_dir_all(dir.join("spec")).unwrap();
    fs::write(dir.join("re/image.bin"), img).unwrap();
    fs::write(
        dir.join("re/segments.tsv"),
        "# seg\n0000\t00000\t000ff\tMAIN\tmain\n",
    )
    .unwrap();
    fs::write(dir.join("re/procs.tsv"), "proc\t0000\t0020\t00020\tMAIN.proc_0020\tnear\nproc\t0000\t0060\t00060\tMAIN.proc_0060\tnear\n").unwrap();
    let spec = "## 1. t\n\n- **DS offset:** `DS:0010`\n- **Element:** string[3] (stride 4); **count:** 2\n- **Used by:** U0AB6.proc_084d CREDIT 1991 U0DB6, MAIN.\n";
    fs::write(dir.join("spec/ds-typed-constants.md"), spec).unwrap();
}

#[test]
fn inline_and_ds_context_come_from_the_procedure_tables_and_the_used_by_line() {
    let scratch = Scratch::new("synthetic");
    synthetic_root(&scratch.0);
    let all = extract(&scratch.0).unwrap();
    let ctx: Vec<(&str, &str)> = all
        .iter()
        .map(|x| (x.id.as_str(), x.context.as_str()))
        .collect();
    assert_eq!(
        ctx,
        [
            ("str_0000_0050", "MAIN.proc_0020, MAIN.proc_0060"),
            ("ds_0010", "U0AB6.proc_084d, U0DB6, MAIN"),
            ("ds_0014", "U0AB6.proc_084d, U0DB6, MAIN")
        ]
    );
    assert_eq!(all[0].ru, "hello");
}

#[test]
fn check_reports_missing_unknown_repeated_changed_and_moved_entries() {
    let all = fresh();
    assert_eq!(check(&all, &all), Vec::<String>::new());
    let mut fewer = all.clone();
    let gone = fewer.remove(all.len() / 2);
    let problems = check(&all, &fewer);
    assert_eq!(problems.len(), 1);
    assert!(
        problems[0].contains(&format!("missing id {}", gone.id)),
        "{problems:?}"
    );
    let mut changed = all.clone();
    changed[0].ru.push('!');
    assert_eq!(check(&all, &changed).len(), 1);
    let mut moved = all.clone();
    moved[0].addr = "0000:ffff".into();
    assert!(check(&all, &moved)[0].contains("differs from the original"));
    let mut repeated = all.clone();
    repeated.push(all[3].clone());
    assert_eq!(
        check(&all, &repeated),
        vec![format!("repeated id {}", all[3].id)]
    );
    let mut unknown = all.clone();
    unknown.push(e("str_ffff_ffff", "x"));
    assert_eq!(
        check(&all, &unknown),
        vec!["unknown id str_ffff_ffff (no string reference)".to_string()]
    );
    // Ukrainian (outside the verbatim rows), context and speaker are the translators' to edit
    let mut edited = all.clone();
    edited[0].uk = "так".into();
    edited[0].speaker = "банк".into();
    edited[0].context = "x".into();
    assert!(check(&all, &edited).is_empty());
}

fn three(rows: [&[&str]; 3]) -> Parts {
    rows.map(|p| p.iter().map(|id| e(id, id)).collect())
}

fn fresh_of(order: &[&str]) -> Vec<Entry> {
    order.iter().map(|id| e(id, id)).collect()
}

#[test]
fn merge_inserts_a_new_id_after_its_predecessor_without_moving_rows() {
    let committed = three([&["a", "b"], &["c"], &["d", "f"]]);
    let merged = merge(committed, &fresh_of(&["a", "b", "c", "d", "e", "f", "g"])).unwrap();
    // e after d in part 3; g after f in part 3; sizes are not re-split to thirds
    assert_eq!(
        ids(&merged),
        vec![vec!["a", "b"], vec!["c"], vec!["d", "e", "f", "g"]]
    );
    let merged = merge(
        three([&["b"], &["c"], &["d"]]),
        &fresh_of(&["a", "b", "c", "d"]),
    )
    .unwrap();
    assert_eq!(
        ids(&merged)[0],
        vec!["a", "b"],
        "no predecessor: start of part 1"
    );
}

#[test]
fn merge_drops_a_removed_id_without_translation_and_refuses_one_with_it() {
    let committed = three([&["a", "b"], &["c"], &["d"]]);
    let merged = merge(committed.clone(), &fresh_of(&["a", "c", "d"])).unwrap();
    assert_eq!(ids(&merged), vec![vec!["a"], vec!["c"], vec!["d"]]);
    let mut translated = committed.clone();
    translated[0][1].uk = "бе".into();
    let CatalogueError::Merge(problems) =
        merge(translated, &fresh_of(&["a", "c", "d"])).unwrap_err()
    else {
        panic!()
    };
    assert_eq!(problems.len(), 1);
    assert!(problems[0].starts_with("b: removed"), "{problems:?}");
    // a uk equal to the ru (a Latin title kept on purpose) is still a translator's work
    let mut same = committed.clone();
    same[0][1].uk = same[0][1].ru.clone();
    assert!(merge(same, &fresh_of(&["a", "c", "d"])).is_err());
    let mut spoken = committed;
    spoken[2][0].speaker = "банк".into();
    assert!(merge(spoken, &fresh_of(&["a", "b", "c"])).is_err());
}

#[test]
fn merge_refreshes_a_stale_row_without_translation_and_refuses_one_with_it() {
    let mut now = fresh_of(&["a", "b"]);
    now[1].ru = "new".into();
    let committed = three([&["a", "b"], &[], &[]]);
    let merged = merge(committed.clone(), &now).unwrap();
    assert_eq!(merged[0][1].ru, "new");
    let mut translated = committed;
    translated[0][1].uk = "бе".into();
    let CatalogueError::Merge(problems) = merge(translated, &now).unwrap_err() else {
        panic!()
    };
    assert!(
        problems[0].starts_with("b: the Russian text changed") && problems[0].contains("\"new\""),
        "{problems:?}"
    );
}

#[test]
fn merge_names_what_changed_and_refuses_a_repeated_id() {
    let mut now = fresh_of(&["a", "b"]);
    now[1].addr = "moved".into();
    let mut committed = three([&["a", "b"], &[], &[]]);
    // address only, no translation: refreshed
    assert_eq!(merge(committed.clone(), &now).unwrap()[0][1].addr, "moved");
    committed[0][1].uk = "бе".into();
    let CatalogueError::Merge(problems) = merge(committed.clone(), &now).unwrap_err() else {
        panic!()
    };
    assert!(
        problems[0].starts_with("b: the address changed"),
        "{problems:?}"
    );
    let mut twice = three([&["a"], &["a"], &[]]);
    twice[1][0].uk = "x".into();
    let CatalogueError::Merge(problems) = merge(twice, &fresh_of(&["a"])).unwrap_err() else {
        panic!()
    };
    assert_eq!(problems, vec!["a: repeated in the catalogue".to_string()]);
}

#[test]
fn merge_keeps_edited_uk_speaker_and_context() {
    let mut committed = three([&["a"], &["b"], &["c"]]);
    for (p, row) in committed.iter_mut().enumerate() {
        row[0].uk = format!("uk{p}");
        row[0].speaker = format!("sp{p}");
        row[0].context = format!("note{p}");
    }
    let merged = merge(committed.clone(), &fresh_of(&["a", "b", "c"])).unwrap();
    assert_eq!(merged, committed);
    // a verbatim row takes its uk from the fresh entry
    let mut fresh_rows = fresh_of(&["a", "b", "c"]);
    fresh_rows[0].uk = "a".into();
    assert_eq!(merge(committed, &fresh_rows).unwrap()[0][0].uk, "a");
    // no committed rows at all: the initial split in thirds
    assert_eq!(
        ids(&merge(Default::default(), &fresh_of(&["a", "b", "c", "d"])).unwrap()),
        vec![vec!["a", "b"], vec!["c", "d"], vec![]]
    );
}

fn run(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_catalogue"))
        .args(args)
        .output()
        .unwrap()
}

fn read_dir_bytes(dir: &Path) -> Vec<Vec<u8>> {
    PART_NAMES
        .iter()
        .map(|n| fs::read(dir.join(n)).unwrap())
        .collect()
}

#[test]
fn generate_is_idempotent_keeps_edits_and_refuses_to_lose_a_translation() {
    let scratch = Scratch::new("generate");
    let dir = scratch.0.join("catalogue");
    fs::create_dir_all(&dir).unwrap();
    for (name, text) in PART_NAMES.iter().zip(render(&fresh())) {
        fs::write(dir.join(name), text).unwrap();
    }
    let (root, dir_arg) = (root(), dir.clone());
    let generate = || run(&["generate".as_ref(), root.as_os_str(), dir_arg.as_os_str()]);
    let before = read_dir_bytes(&dir);
    assert_eq!(generate().status.code(), Some(0));
    assert_eq!(
        read_dir_bytes(&dir),
        before,
        "generate on a current catalogue changes nothing"
    );
    // an edited uk survives, in the same file at the same line
    let p = dir.join(PART_NAMES[1]);
    let text = fs::read_to_string(&p).unwrap();
    let edited: Vec<String> = text
        .lines()
        .enumerate()
        .map(|(n, l)| {
            if n == 3 {
                l.replacen("\t\t", "\tтак\t", 1)
            } else {
                l.to_string()
            }
        })
        .collect();
    fs::write(
        &p,
        edited.iter().map(|l| format!("{l}\n")).collect::<String>(),
    )
    .unwrap();
    let before = read_dir_bytes(&dir);
    assert_eq!(generate().status.code(), Some(0));
    assert_eq!(read_dir_bytes(&dir), before);
    assert!(fs::read_to_string(&p)
        .unwrap()
        .lines()
        .nth(3)
        .unwrap()
        .contains("\tтак\t"));
    // a row with a translation whose id is no longer extracted: exit 1, naming it, nothing written
    let mut text = fs::read_to_string(dir.join(PART_NAMES[2])).unwrap();
    text.push_str("str_ffff_0000\tffff:0000\tx\tикс\tctx\t\n");
    fs::write(dir.join(PART_NAMES[2]), text).unwrap();
    let before = read_dir_bytes(&dir);
    let out = generate();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("str_ffff_0000: removed"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(read_dir_bytes(&dir), before);
}

#[test]
fn binary_exits_0_on_the_catalogue_and_1_when_a_line_is_removed() {
    let scratch = Scratch::new("check");
    let dir = &scratch.0;
    let mut entries = fresh();
    entries.iter_mut().for_each(|e| e.speaker = "system".into());
    for (name, text) in PART_NAMES.iter().zip(render(&entries)) {
        fs::write(dir.join(name), text).unwrap();
    }
    write_screen_image(&root(), dir).unwrap();
    let root = root();
    let check_run = || run(&["check".as_ref(), root.as_os_str(), dir.as_os_str()]);
    assert_eq!(check_run().status.code(), Some(0));
    let p = dir.join(PART_NAMES[1]);
    let text = fs::read_to_string(&p).unwrap();
    let removed = text.lines().nth(5).unwrap().to_string();
    fs::write(
        &p,
        text.lines()
            .filter(|l| *l != removed)
            .map(|l| format!("{l}\n"))
            .collect::<String>(),
    )
    .unwrap();
    let out = check_run();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("missing id"));
}

/// PR-232 r1 QUAL 3: the binary exits 1 on a stale picture file, naming it.
#[test]
fn binary_exits_1_on_a_stale_screen_image() {
    let scratch = Scratch::new("check-image");
    let dir = &scratch.0;
    let mut entries = fresh();
    entries.iter_mut().for_each(|e| e.speaker = "system".into());
    for (name, text) in PART_NAMES.iter().zip(render(&entries)) {
        fs::write(dir.join(name), text).unwrap();
    }
    write_screen_image(&root(), dir).unwrap();
    let root = root();
    let check_run = || run(&["check".as_ref(), root.as_os_str(), dir.as_os_str()]);
    assert_eq!(check_run().status.code(), Some(0));
    let mut bytes = fs::read(dir.join(SCREEN_IMAGE_FILE)).unwrap();
    bytes[0] ^= 1;
    fs::write(dir.join(SCREEN_IMAGE_FILE), bytes).unwrap();
    let out = check_run();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains(SCREEN_IMAGE_FILE));
}

#[test]
fn a_bad_subcommand_reports_usage_even_without_an_image() {
    let out = run(&["frobnicate".as_ref(), "/nonexistent-root".as_ref()]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("usage") && !err.contains("image.bin"), "{err}");
}

#[test]
fn committed_catalogue_is_current_split_in_three_named_files_and_has_no_set_operand() {
    let all = fresh();
    let committed =
        load(&root().join("spec/catalogue")).expect("spec/catalogue (run `catalogue generate`)");
    assert_eq!(check(&all, &committed), Vec::<String>::new());
    let parts = load_parts(&root().join("spec/catalogue")).unwrap();
    assert!(parts.iter().all(|p| !p.is_empty()));
    assert_eq!(parts.iter().map(Vec::len).sum::<usize>(), all.len());
    assert_eq!(
        render_parts(&parts).concat(),
        PART_NAMES
            .map(|n| fs::read_to_string(root().join("spec/catalogue").join(n)).unwrap())
            .concat(),
        "committed files are in canonical form"
    );
    assert_eq!(split(&all).iter().map(Vec::len).sum::<usize>(), all.len());
    for seg in ["0000", "05d0", "0ab6", "0db6", "13f2"] {
        let asm = fs::read_to_string(root().join(format!("re/asm/{seg}.asm")))
            .expect("re/asm (run tools/regen.sh)");
        for operand in set_operands(seg, &asm) {
            assert!(
                committed.iter().all(|c| c.id != operand),
                "{operand} is a System.Set* operand"
            );
        }
    }
}

#[test]
fn malformed_re_tables_give_an_error_naming_the_file_and_line() {
    let scratch = Scratch::new("malformed");
    for (file, text, line) in [
        ("re/procs.tsv", "proc\t0000\t0020\tzz\tMAIN.proc_0020\n", 1),
        ("re/procs.tsv", "# c\nproc\t0000\t0020\t00020\n", 2),
        ("re/segments.tsv", "0000\t00000\tnothex\tMAIN\n", 1),
        ("re/segments.tsv", "0000\t00000\tfffffff\tMAIN\n", 1),
    ] {
        synthetic_root(&scratch.0);
        fs::write(scratch.0.join(file), text).unwrap();
        let err = extract(&scratch.0).unwrap_err();
        let CatalogueError::Tsv {
            file: blamed,
            line: at,
            ..
        } = &err
        else {
            panic!("{err:?}")
        };
        assert_eq!((blamed.as_str(), *at), (file, line), "{err}");
    }
}

#[test]
fn a_failed_write_leaves_all_three_part_files_as_they_were() {
    let scratch = Scratch::new("atomic");
    let dir = &scratch.0;
    let old = three([&["a"], &["b"], &["c"]]);
    catalogue::write(dir, &old).unwrap();
    let before = read_dir_bytes(dir);
    fs::create_dir(dir.join(".part3.tsv.tmp")).unwrap(); // the third temporary file cannot be created
    assert!(catalogue::write(dir, &three([&["x"], &["y"], &["z"]])).is_err());
    assert_eq!(read_dir_bytes(dir), before);
}

fn row(id: &str, ru: &str, uk: &str, context: &str) -> Entry {
    Entry {
        uk: uk.into(),
        context: context.into(),
        speaker: "system".into(),
        ..e(id, ru)
    }
}

fn gloss() -> Vec<GlossaryRow> {
    vec![GlossaryRow {
        english: "bank".into(),
        ru: "Банк".into(),
        uk: "банк".into(),
    }]
}

/// Each rule is shown failing on a planted row and passing on the repaired one.
#[test]
fn lint_errors_on_width_russian_letters_and_speaker_and_only_warns_on_the_glossary() {
    let caps = BTreeMap::from([("ds_0001".to_string(), 5usize), ("ds_0002".to_string(), 12)]);
    let none = BTreeSet::new();
    let errors = |rows: &[Entry]| lint(rows, &gloss(), &caps, &none).errors;
    assert!(errors(&[row("a", "Банк тут", "банк тут", "c")]).is_empty());
    // W: no longer than ru
    let p = errors(&[row("a", "Банк", "банк тут", "c")]);
    assert!(
        p.len() == 1 && p[0].contains("8 characters, the limit is 4"),
        "{p:?}"
    );
    // W: a DS row may use its string[N] where that is wider than ru; over N it fails even when marked
    assert!(errors(&[row("ds_0002", "Банк", "банк тут", "c")]).is_empty());
    assert!(errors(&[row("ds_0001", "Банк", "банк тут", "[no-fit: x]")])[0].contains("limit is 5"));
    // W: [no-fit: reason], the self-sizing box markers (74 columns) and a stated window
    assert!(errors(&[row("a", "Банк", "банк тут", "c [no-fit: box grows]")]).is_empty());
    let sixty = "я".repeat(60);
    let eighty = "я".repeat(80);
    assert!(errors(&[row("a", "Банк", &sixty, "[box74: message box]")]).is_empty());
    assert!(errors(&[row("a", "Банк", &sixty, "MessageBox sizes itself")]).is_empty());
    assert!(
        errors(&[row("a", "Банк", &eighty, "[box74: message box]")])[0].contains("limit is 74")
    );
    assert!(errors(&[row(
        "a",
        "Банк",
        &sixty,
        "width: inside the 63-column window"
    )])
    .is_empty());
    assert!(!errors(&[row(
        "a",
        "Банк",
        &sixty,
        "width: inside the 40-column window"
    )])
    .is_empty());
    // the width-exempt list: honoured, and an entry that fits is stale
    let ex = BTreeSet::from(["a".to_string()]);
    assert!(
        lint(&[row("a", "Банк", "банк тут", "c")], &gloss(), &caps, &ex)
            .errors
            .is_empty()
    );
    assert!(
        lint(&[row("a", "Банк тут", "банк", "c")], &gloss(), &caps, &ex).errors[0].contains("fits")
    );
    // U
    assert!(errors(&[row("a", "Банк тут", "банк эту", "c")])[0].contains("Russian letter"));
    // S: ASCII letters, digits, spaces and `_`; not empty, not Cyrillic
    let mut r = row("a", "Банк тут", "банк тут", "c");
    for ok in ["system", "fire brigade", "tv_2"] {
        r.speaker = ok.into();
        assert!(errors(std::slice::from_ref(&r)).is_empty(), "{ok}");
    }
    for bad in ["Механик", "", "  "] {
        r.speaker = bad.into();
        assert!(
            errors(std::slice::from_ref(&r))[0].contains("speaker"),
            "{bad:?}"
        );
    }
    // G is a warning: it prints and does not fail; [term-exempt: reason] silences it
    let term = lint(
        &[row("a", "Банк тут", "каса тут", "c")],
        &gloss(),
        &caps,
        &none,
    );
    assert!(term.errors.is_empty() && term.warnings[0].contains("glossary term"));
    let quiet = lint(
        &[row("a", "Банк тут", "каса тут", "c [term-exempt: pun]")],
        &gloss(),
        &caps,
        &none,
    );
    assert!(quiet.warnings.is_empty());
    // the term is found at a word start only: «Годом» does not hold «дом»
    let house = vec![GlossaryRow {
        english: "house".into(),
        ru: "Дом".into(),
        uk: "будинок".into(),
    }];
    assert!(
        lint(&[row("a", "Годом", "Роком", "c")], &house, &caps, &none)
            .warnings
            .is_empty()
    );
    // a verbatim row (uk = ru) is exempt from W and G; U still applies unless the context says verbatim
    assert!(errors(&[row("a", "Банк Ъ", "Банк Ъ", "c verbatim")]).is_empty());
    assert!(!errors(&[row("a", "Банк Ъ", "Банк Ъ", "c")]).is_empty());
}

#[test]
fn the_glossary_table_is_parsed() {
    let g = glossary(&fs::read_to_string(root().join("spec/glossary.md")).unwrap());
    assert!(g.len() > 80);
    assert!(g
        .iter()
        .any(|r| r.english == "bank" && r.ru == "Банк" && r.uk == "банк"));
}

#[test]
fn quoted_text_missing_from_the_catalogue_is_reported_unless_allowed() {
    let cat = [e("a", "Мы приняли  дело на рассмотрение")];
    let file = |t: &str| vec![("n.md".to_string(), t.to_string())];
    let none = BTreeSet::new();
    // present (space runs and case do not matter), placeholders cut the quote
    assert!(note_problems(
        &file("`мы приняли дело на рассмотрение` и '<name>: Мы приняли дело...'"),
        &cat,
        &none
    )
    .is_empty());
    let p = note_problems(&file("see `Совершенно новая строка`"), &cat, &none);
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].contains("n.md:1") && p[0].contains("совершенно новая строка"));
    let allowed = BTreeSet::from(["совершенно новая строка".to_string()]);
    assert!(note_problems(&file("see `Совершенно новая строка`"), &cat, &allowed).is_empty());
    // fewer than four Cyrillic letters is not a string reference
    assert!(note_problems(&file("`Да`"), &cat, &none).is_empty());
    // an apostrophe inside a word or after a plural s is no quote mark, so the real quote after it is still read
    for line in [
        "the screen shows 'Новая строка'",
        "the player's screen shows 'Новая строка'",
        "the players' screen shows 'Новая строка'",
    ] {
        let p = note_problems(&file(line), &cat, &none);
        assert_eq!(p.len(), 1, "{line}: {p:?}");
        assert!(p[0].contains("новая строка"), "{p:?}");
    }
    // the dc6 shape: a possessive before several quoted strings must not hide them
    let p = note_problems(&file("President's order: 'Горсовет', 'Реклама'"), &cat, &none);
    assert_eq!(p.len(), 2, "{p:?}");
    // a possessive with no quote reports nothing
    assert!(note_problems(&file("the player's screen"), &cat, &none).is_empty());
}

#[test]
fn text_in_the_typed_constant_region_outside_the_catalogue_is_reported() {
    let mut img = vec![0u8; DS_BASE + 0x1d10];
    img[DS_BASE + 0x100] = 3;
    img[DS_BASE + 0x101..DS_BASE + 0x104].copy_from_slice(&[0x8a, 0xae, 0xe2]); // «Кот» in CP866
    let known = [row("ds_0100", "Кот", "", "U0000")];
    assert!(uncovered_ds_text(&img, &known, &NON_TEXT_DS).is_empty());
    let p = uncovered_ds_text(&img, &[], &NON_TEXT_DS);
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].starts_with("DS:0101") && p[0].contains("Кот"));
    // Real48 tables are skipped
    img[DS_BASE + 0x1c60..DS_BASE + 0x1c63].copy_from_slice(b"abc");
    assert_eq!(uncovered_ds_text(&img, &known, &NON_TEXT_DS).len(), 0);
}

/// The real tree: the screen image and the runtime-error texts are entries, nothing the notes quote is missing, part 3 is
/// translated with a speaker on every row, and the whole catalogue passes the lint.
#[test]
fn the_real_catalogue_is_complete_and_part3_is_translated() {
    let all = fresh();
    let by = |id: &str| {
        all.iter()
            .find(|e| e.id == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    assert!(by("img_0ab6_205b").ru.contains("CONTRACT HOUSE"));
    assert_eq!(by("img_0ab6_205b").uk, by("img_0ab6_205b").ru);
    assert_eq!(by("rtl_1462_01ef").ru, "Runtime error ");
    assert_eq!(by("rtl_1462_01fe").ru, " at ");
    let dir = root().join("spec/catalogue");
    let committed = load(&dir).unwrap();
    assert!(check(&all, &committed).is_empty());
    assert_eq!(
        complete(&root(), &dir, &committed).unwrap(),
        Vec::<String>::new()
    );
    let part3 = &load_parts(&dir).unwrap()[2];
    for r in part3 {
        assert!(!r.uk.is_empty(), "{} has no Ukrainian", r.id);
        assert!(!r.speaker.is_empty(), "{} has no speaker", r.id);
    }
    let g = glossary(&fs::read_to_string(root().join("spec/glossary.md")).unwrap());
    let exempt = catalogue::width_exempt(&dir).unwrap();
    let problems = lint(part3, &g, &ds_caps(&root()).unwrap(), &exempt).errors;
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A catalogue directory next to a synthetic root, with the two list files `check` and `complete` read.
fn planted(dir: &Path, part3_rows: &str) -> PathBuf {
    synthetic_root(dir);
    fs::write(dir.join("spec/glossary.md"), "| a | b | c | d | e |\n").unwrap();
    fs::create_dir_all(dir.join("re/decomp")).unwrap();
    let cat = dir.join("cat");
    fs::create_dir_all(&cat).unwrap();
    let out = run(&["generate".as_ref(), dir.as_os_str(), cat.as_os_str()]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for name in PART_NAMES {
        let p = cat.join(name);
        let text = fs::read_to_string(&p).unwrap();
        let fixed = text.lines().map(|l| {
            let mut f: Vec<&str> = l.split('\t').collect();
            if f.len() == 6 && f[0] != "id" && !f[3].is_empty() && f[5].is_empty() {
                f[5] = "system";
            }
            format!("{}\n", f.join("\t"))
        });
        fs::write(&p, fixed.collect::<String>()).unwrap();
    }
    if !part3_rows.is_empty() {
        let p = cat.join("part3.tsv");
        let mut t = fs::read_to_string(&p).unwrap();
        t.push_str(part3_rows);
        fs::write(p, t).unwrap();
    }
    cat
}

/// The binary's `check` runs the lint and `complete` runs the note and typed-constant scans: each goes red on a planted
/// case, so a command that stops calling its scan is caught.
#[test]
fn the_check_and_complete_commands_call_their_scans() {
    let s = Scratch::new("scans");
    let cat = planted(&s.0, "");
    let (root, cat_arg) = (s.0.as_os_str(), cat.as_os_str());
    let go = |cmd: &str| run(&[cmd.as_ref(), root, cat_arg]);
    assert!(go("check").status.success());
    assert!(go("complete").status.success());
    // check: a width error from the lint (ds_0014 is `cd` in a string[3])
    let t3 = cat.join("part3.tsv");
    let good = fs::read_to_string(&t3).unwrap();
    let planted = good
        .replace("cd\t\t", "cd\tabcdefg\t")
        .replace("MAIN\t\n", "MAIN\tsystem\n");
    assert_ne!(planted, good);
    fs::write(&t3, &planted).unwrap();
    let out = go("check");
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("limit is 3"));
    fs::write(&t3, good).unwrap();
    assert!(go("check").status.success());
    // complete: a quoted game text that is in no entry
    fs::write(
        s.0.join("re/decomp/dc1.notes.md"),
        "see `Совершенно новая строка`\n",
    )
    .unwrap();
    let out = go("complete");
    assert!(
        !out.status.success()
            && String::from_utf8_lossy(&out.stderr).contains("совершенно новая строка")
    );
    fs::write(s.0.join("re/decomp/dc1.notes.md"), "").unwrap();
    // complete: text in the typed-constant region that no entry covers
    let mut img = fs::read(s.0.join("re/image.bin")).unwrap();
    img[DS_BASE + 0x40..DS_BASE + 0x43].copy_from_slice(&[0x8a, 0xae, 0xe2]);
    fs::write(s.0.join("re/image.bin"), img).unwrap();
    let out = go("complete");
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("DS:0040"));
}

#[test]
fn parse_rejects_malformed_escapes_and_keeps_valid_ones() {
    let row = |cell: &str| format!("{}\nid\ta\tr\t{cell}\tc\ts\n", catalogue::HEADER);
    for bad in ["\\x", "\\x1", "\\xzz", "\\x+f", "\\x-1", "\\q", "a\\"] {
        let e = parse(&row(bad)).unwrap_err().to_string();
        assert!(e.contains(":2") || e.contains("line 2"), "{bad}: {e}");
    }
    assert_eq!(parse(&row("\\x0f\\t\\n\\r\\\\")).unwrap()[0].uk, "\x0f\t\n\r\\");
}

// ---- KOM-210: the remake-only part (R42 addendum 2) ----

fn remake_row(id: &str, addr: &str, ru: &str, uk: &str) -> Entry {
    Entry { id: id.into(), addr: addr.into(), ru: ru.into(), uk: uk.into(), context: "width: inside the 41-column span".into(), speaker: "system".into() }
}

#[test]
fn check_remake_takes_a_good_row_and_names_each_fault() {
    let good = remake_row("rmk_a", "-", "-", "Звук");
    assert_eq!(catalogue::check_remake(std::slice::from_ref(&good), &[]), Vec::<String>::new());
    let cases = [
        (remake_row("str_0000_0000", "-", "-", "Звук"), "does not start with rmk_"),
        (remake_row("rmk_b", "0000:0000", "-", "Звук"), "has addr"),
        (remake_row("rmk_b", "-", "Звук", "Звук"), "has addr"),
        (remake_row("rmk_b", "-", "-", ""), "has no uk"),
        (good.clone(), "repeated id rmk_a"),
    ];
    for (row, want) in cases {
        let rows = [good.clone(), row];
        let problems = catalogue::check_remake(&rows, &[]);
        assert!(problems.len() == 1 && problems[0].contains(want), "{want}: {problems:?}");
    }
    let problems = catalogue::check_remake(&[], std::slice::from_ref(&good));
    assert!(problems.len() == 1 && problems[0].contains("in a listing part"), "{problems:?}");
}

/// The binary's `check` reads `remake.tsv`: a good row passes, a row with a wrong id, a Russian letter or too wide a text fails,
/// and a missing file is no rows.
#[test]
fn the_check_command_reads_and_lints_the_remake_part() {
    let s = Scratch::new("remake");
    let cat = planted(&s.0, "");
    let (root, cat_arg) = (s.0.as_os_str(), cat.as_os_str());
    let check = || run(&["check".as_ref(), root, cat_arg]);
    assert!(check().status.success(), "no remake.tsv is no rows");
    let write = |id: &str, uk: &str| {
        let row = format!("{}\n{id}\t-\t-\t{uk}\tline; width: inside the 10-column span\tsystem\n", catalogue::HEADER);
        fs::write(cat.join(catalogue::REMAKE_PART), row).unwrap();
    };
    write("rmk_ok", "Tab Звук");
    let out = check();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    for (id, uk, want) in [
        ("ok", "Tab Звук", "does not start with rmk_"),
        ("rmk_ru", "Звукы", "Russian letter"),
        ("rmk_wide", "Tab Швидкість", "the limit is 10"),
    ] {
        write(id, uk);
        let out = check();
        assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains(want), "{id}: {}", String::from_utf8_lossy(&out.stderr));
    }
}

/// KOM-232: the opening picture is data. `spec/catalogue/img_0ab6_205b.bin` is the 4000 bytes at `0AB6:205B` (lin 0CBBB), as
/// `generate` writes them, and `check` refuses a file that differs from the image.
#[test]
fn the_screen_image_file_is_the_pictures_4000_bytes() {
    let image = fs::read(root().join("re/image.bin")).expect("re/image.bin (run tools/regen.sh)");
    let picture = &image[0xCBBB..0xCBBB + 4000];
    assert_eq!(fs::read(root().join("spec/catalogue").join(SCREEN_IMAGE_FILE)).unwrap(), picture);
    let scratch = Scratch::new("screen-image");
    write_screen_image(&root(), &scratch.0).unwrap();
    assert_eq!(fs::read(scratch.0.join(SCREEN_IMAGE_FILE)).unwrap(), picture);
    assert!(screen_image_problems(&root(), &scratch.0).is_empty());
    let mut stale = picture.to_vec();
    stale[1] ^= 1;
    fs::write(scratch.0.join(SCREEN_IMAGE_FILE), stale).unwrap();
    assert_eq!(screen_image_problems(&root(), &scratch.0), [format!("{SCREEN_IMAGE_FILE} differs from 0AB6:205B; run catalogue generate")]);
    fs::remove_file(scratch.0.join(SCREEN_IMAGE_FILE)).unwrap();
    assert_eq!(screen_image_problems(&root(), &scratch.0).len(), 1);
}
