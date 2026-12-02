//! Every catalogue-id literal in `remake/` is a row of `spec/catalogue` (KOM-110, KOM-138 r1 SPEC 2). The use cases now name their
//! ids through `Line::msg("…")`, `Line::with("…", …)` and `Line::named(name, "…")`, and in tuples and arrays, so the scan looks at
//! every string literal that starts with a catalogue prefix, not at one call form.
use app::ports::{MessageId, Messages};
use std::path::{Path, PathBuf};

const PREFIXES: [&str; 5] = ["str_", "ds_", "rtl_", "img_", "rmk_"];

/// The id-shaped literals of `source`: `"` + a prefix + lowercase hex digits and `_` + `"`.
fn id_literals(source: &str) -> Vec<String> {
    source
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| PREFIXES.iter().any(|p| s.starts_with(p)) && s.len() > 4)
        .filter(|s| s.chars().all(|c| c.is_ascii_digit() || ('a'..='z').contains(&c) || c == '_'))
        .map(String::from)
        .collect()
}

fn missing(source: &str) -> Vec<String> {
    let uk = adapter_messages::MessagesUk::new().unwrap();
    id_literals(source).into_iter().filter(|id| uk.text(MessageId(Box::leak(id.clone().into_boxed_str())), &[]).is_err()).collect()
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn the_scan_sees_each_call_form_and_a_tuple() {
    let src = r#"Line::msg("str_0000_1e6b") Line::with("zzz_1", v) Line::named(n, "str_0000_1e6x") Some(("ds_00zz", "ds_0002")) ["img_0ab6_205b"]"#;
    assert_eq!(missing(src), ["str_0000_1e6x", "ds_00zz"]);
}

#[test]
fn every_catalogue_id_literal_in_remake_is_a_row() {
    let me = Path::new(file!()).file_name().unwrap().to_owned();
    // adapter-messages' own scan test holds deliberately unknown ids
    let other_scan = Path::new("adapter-messages/tests/catalogue.rs");
    let mut files = vec![];
    rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join(".."), &mut files);
    let mut seen = 0;
    let skip = |f: &PathBuf| f.file_name() == Some(&me) || f.ends_with(other_scan) || f.components().any(|c| c.as_os_str() == "target");
    for f in files.iter().filter(|f| !skip(f)) {
        let source = std::fs::read_to_string(f).unwrap();
        seen += id_literals(&source).len();
        let bad = missing(&source);
        assert!(bad.is_empty(), "{}: {bad:?}", f.display());
    }
    assert!(seen > 200, "the scan saw only {seen} id literals");
}
