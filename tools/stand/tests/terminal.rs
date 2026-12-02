//! The stand's error line must not send the emulator's or the path's control bytes to the terminal (KOM-90 F3).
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
