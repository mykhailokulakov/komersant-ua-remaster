#![cfg(unix)]
use std::process::Command;

#[test]
fn error_line_has_no_raw_escape() {
    let out = Command::new(env!("CARGO_BIN_EXE_stand")).args(["run", "no-such-\x1b]0;pwned\x07.in", "out"]).output().unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("stand: no-such-\\x1b]0;pwned\\x07.in"), "{err:?}");
    assert!(err.chars().all(|c| !c.is_control() || c == '\n'), "{err:?}");
}

#[test]
fn report_keeps_line_breaks() {
    assert_eq!(stand::report("a\x1b\nb"), "stand: a\\x1b\nb");
}

#[test]
fn a_run_without_the_executable_creates_no_outdir() {
    let d = std::env::temp_dir().join(format!("stand-noexe-run-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("original")).unwrap();
    std::fs::write(d.join("run.in"), "seed none\nclock vclock\nwait 5\npace 10\nkeys enter\ndump start 0 every 1 count 1\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_stand")).env("STAND_ORIGINAL", d.join("original")).arg("run").arg(d.join("run.in")).arg(d.join("out")).output().unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("stand: original/COMERSNT.EXE not found"), "{err:?}");
    assert!(!d.join("out").exists(), "OUTDIR made: {err:?}");
    std::fs::remove_dir_all(&d).unwrap();
}
