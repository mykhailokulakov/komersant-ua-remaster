use catalogue::{load_public, text_problems, Entry, HEADER, PART_NAMES};

fn row(uk: &str, context: &str, speaker: &str) -> Entry {
    Entry { id: "str_x".into(), addr: "0000:0001".into(), ru: String::new(), uk: uk.into(), context: context.into(), speaker: speaker.into() }
}

#[test]
fn speaker_and_russian_letters_are_checked_without_the_russian_column() {
    assert!(text_problems(&row("Добрий день", "", "system")).is_empty());
    assert!(text_problems(&row("", "", "")).is_empty(), "a row not yet translated");
    assert!(text_problems(&row("Такы", "", "system"))[0].contains("Russian letter 'ы'"));
    assert!(text_problems(&row("Такы", "verbatim", "system")).is_empty());
    assert!(text_problems(&row("Так", "", "сек ретар"))[0].contains("speaker"));
    for context in ["the original reads «щёлк»", "verbatim: «съел»"] {
        assert!(text_problems(&row("Так", context, "system"))[0].contains("Russian letter"), "{context}");
    }
}

#[test]
fn the_parts_load_without_ru_tsv() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("cat-public");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (n, name) in PART_NAMES.iter().enumerate() {
        std::fs::write(dir.join(name), format!("{HEADER}\nstr_{n}\t0000:000{n}\tТак\tctx\tsystem\n")).unwrap();
    }
    let rows = load_public(&dir).unwrap();
    assert_eq!(rows.iter().map(|r| (r.id.as_str(), r.ru.as_str(), r.uk.as_str())).collect::<Vec<_>>(), [("str_0", "", "Так"), ("str_1", "", "Так"), ("str_2", "", "Так")]);
    std::fs::remove_file(dir.join(PART_NAMES[1])).unwrap();
    assert!(load_public(&dir).unwrap_err().to_string().contains("part2.tsv"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_public_check_lints_the_parts_and_the_remake_rows() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("cat-public-check");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, rows: &str| std::fs::write(dir.join(name), format!("{HEADER}\n{rows}")).unwrap();
    let wide = "ш".repeat(75);
    write(PART_NAMES[0], "str_0\t0000:0000\tТак\tctx\tsystem\n");
    write(PART_NAMES[1], "str_1\t0000:0001\tТакы\tctx\tsystem\n");
    write(PART_NAMES[2], &format!("str_2\t0000:0002\t{wide}\tctx\tsystem\n"));
    write("remake.tsv", &format!("rmk_a\t-\t{wide}\t[box74: r]\tsystem\nrmk_b\t-\tТак\t[box74: r]\t\nx_c\t-\tТак\t[box74: r]\tsystem\n"));
    let got = catalogue::public_problems(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got.len(), 4, "{got:?}");
    assert!(got[0].starts_with("remake.tsv: id x_c does not start with rmk_"), "{got:?}");
    assert!(got[1].starts_with("str_1: Russian letter 'ы'"), "{got:?}");
    assert!(got[2].starts_with("rmk_a: uk is 75 characters, the limit is 74"), "{got:?}");
    assert!(got[3].starts_with("rmk_b: speaker"), "{got:?}");
}
