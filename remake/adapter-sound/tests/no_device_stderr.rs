#![cfg(target_os = "linux")]

use adapter_sound::PcSpeaker;
use app::ports::Speaker;
use std::process::Command;

const CHILD: &str = "KOMERSANT_NO_DEVICE_CHILD";

struct Silent;
impl Speaker for Silent {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
    fn beep(&mut self) {}
    fn set_on(&mut self, _: bool) {}
}

#[test]
fn opening_the_speaker_writes_nothing_to_stderr() {
    if std::env::var_os(CHILD).is_some() {
        if let Ok(mut s) = PcSpeaker::open(Box::new(Silent)) {
            s.sound(1000);
            s.no_sound();
        }
        return;
    }
    let me = std::env::current_exe().unwrap();
    let out = Command::new(me)
        .args(["--exact", "opening_the_speaker_writes_nothing_to_stderr", "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "child failed: {stdout}");
    assert!(stdout.contains("test result: ok. 1 passed"), "the child ran no test: {stdout}");
    assert_eq!(String::from_utf8_lossy(&out.stderr), "", "the speaker wrote to stderr");
}
