//! A path with terminal escapes reaches the error text; the binary must not print it raw (KOM-90 F3).
use std::process::Command;

#[test]
fn error_text_has_no_raw_escape() {
    let root = std::env::temp_dir().join(format!("cat-\x1b]0;pwned\x07-{}", std::process::id()));
    std::fs::write(&root, "not a directory").unwrap(); // `write` fails on it with the path in the message
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."); // needs re/image.bin (tools/regen.sh)
    let out = Command::new(env!("CARGO_BIN_EXE_catalogue")).arg("generate").arg(repo).arg(&root).output().unwrap();
    std::fs::remove_file(&root).unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("\\x1b]0;pwned\\x07"), "{err:?}");
    assert!(err.chars().all(|c| !c.is_control() || c == '\n'), "{err:?}");
}

/// A committed row whose id holds the escape: `check` names it in a problem line, `generate` in a two-line error.
fn scratch_catalogue_with_escape_id(tag: &str) -> std::path::PathBuf {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cat-esc-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in std::fs::read_dir(repo.join("spec/catalogue")).unwrap() {
        let f = f.unwrap();
        std::fs::copy(f.path(), dir.join(f.file_name())).unwrap();
    }
    let mut part3 = std::fs::read(dir.join("part3.tsv")).unwrap();
    part3.extend_from_slice(b"str_zz\x1b]0;pwned\x07\t0DB6:0001\tx\ty\tctx\tspeaker\n");
    std::fs::write(dir.join("part3.tsv"), part3).unwrap();
    dir
}

fn run_on(cmd: &str, dir: &std::path::Path) -> String {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(env!("CARGO_BIN_EXE_catalogue")).arg(cmd).arg(repo).arg(dir).output().unwrap();
    assert!(!out.status.success());
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn check_problem_lines_go_through_printable() {
    let err = run_on("check", &scratch_catalogue_with_escape_id("check"));
    assert!(err.contains("unknown id str_zz\\x1b]0;pwned\\x07"), "{err:?}");
    assert!(err.chars().all(|c| !c.is_control() || c == '\n'), "{err:?}");
}

#[test]
fn a_multi_line_error_keeps_its_line_break_and_escapes_the_rest() {
    let err = run_on("generate", &scratch_catalogue_with_escape_id("generate"));
    assert!(err.contains("str_zz\\x1b]0;pwned\\x07: removed"), "{err:?}");
    assert!(err.trim_end().ends_with("\nnothing written"), "{err:?}");
    assert!(err.chars().all(|c| !c.is_control() || c == '\n'), "{err:?}");
}
