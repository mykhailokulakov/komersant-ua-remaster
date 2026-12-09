use adapter_highscores::{file_name, is_score_char, txt_name, HighScoreFiles};
use app::ports::{HighScoreRepository, SaveProblem, ScoreProblem};
use domain::high_scores::{ScoreRow, ScoreTable, ShippedPlayer};
use domain::real48::Real48;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rada-1991")
}

fn dir(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("adapter-highscores-write-{test}"));
    if dir.exists() {
        #[cfg(target_os = "macos")]
        let _ = Command::new("chflags").arg("-R").arg("nouchg").arg(&dir).status();
        #[cfg(unix)]
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o755));
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn link_file(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(target, link).unwrap();
}

fn link_dir(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(target, link).unwrap();
}

fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

fn row(name: &str, grobl: [u8; 6], time: i32, score: u16, date: &str) -> ScoreRow {
    ScoreRow {
        name: name.into(),
        grobl: Real48::from_bytes(grobl),
        land: Real48::from_i32(7),
        oil: Real48::from_bytes([0x81, 0, 0, 0, 0, 0x80]),
        time,
        score,
        date: date.into(),
        shipped: None,
    }
}

fn table() -> ScoreTable {
    let mut t = ScoreTable::empty();
    t.rows[0] = row("Іван", [0x91, 0x12, 0x34, 0x56, 0x78, 0x1a], i32::MAX, u16::MAX, "30-11-26");
    t.rows[1] = row("Ґанок", [0x8e, 0xc3, 0xf5, 0x28, 0xa5, 0x8c], i32::MIN, 300, "1-01-27");
    t.rows[2] = row("Мар’яна", [0; 6], -1, 299, "2-01-27");
    t.rows[3] = row("№╬║ ♥\u{a0}☺", [0x81, 0, 0, 0, 0, 0], 800, 7, "DD-MM-YY");
    t.rows[4] = ScoreRow { shipped: None, ..HighScoreFiles::new(data()).load(0).unwrap().rows[1].clone() };
    t.rows[14] = ScoreTable::zeroed().rows[0].clone();
    t
}

#[test]
fn a_table_written_and_read_back_is_equal() {
    let d = dir("round-trip");
    let files = HighScoreFiles::new(&d);
    files.save(3, &table()).unwrap();
    assert_eq!(files.load(3), Ok(table()));
    assert_eq!(entries(&d), ["COMERS03.TXT"], "one file, no temp file left");
    let text = fs::read_to_string(d.join("COMERS03.TXT")).unwrap();
    assert!(text.starts_with("KOMERSANT SCORES 1\nІван\t911234567"), "{text}");
    assert_eq!(text.lines().count(), 16);
}

#[test]
fn txt_name_pads_the_table_number_to_two_digits() {
    assert_eq!([txt_name(0), txt_name(9), txt_name(10)], ["COMERS00.TXT", "COMERS09.TXT", "COMERS10.TXT"]);
}

#[test]
fn an_original_rec_is_still_read_and_never_written() {
    let d = dir("rec");
    let rec = fs::read(data().join(file_name(0))).unwrap();
    fs::write(d.join(file_name(0)), &rec).unwrap();
    let files = HighScoreFiles::new(&d);
    let old = files.load(0).unwrap();
    assert_eq!(old, HighScoreFiles::new(data()).load(0).unwrap());
    assert_eq!(old.rows[0].name, "roma");
    files.save(0, &table()).unwrap();
    let mut shown = table();
    shown.rows[4].shipped = Some(ShippedPlayer::Viktor);
    assert_eq!(files.load(0), Ok(shown), "the .TXT wins over the .REC");
    assert_eq!(fs::read(d.join(file_name(0))).unwrap(), rec);
}

#[test]
fn a_refused_txt_does_not_fall_back_to_the_rec() {
    let d = dir("no-fallback");
    fs::copy(data().join(file_name(0)), d.join(file_name(0))).unwrap();
    fs::write(d.join(txt_name(0)), "KOMERSANT SCORES 2\n").unwrap();
    assert_eq!(HighScoreFiles::new(&d).load(0), Err(ScoreProblem::BadFormat { line: 1 }));
}

fn with_line(line: usize, text: &str) -> String {
    let d = dir(&format!("with-line-{line}"));
    HighScoreFiles::new(&d).save(0, &table()).unwrap();
    let mut lines: Vec<String> = fs::read_to_string(d.join(txt_name(0))).unwrap().lines().map(String::from).collect();
    lines[line - 1] = text.into();
    lines.join("\n") + "\n"
}

fn load_text(test: &str, bytes: &[u8]) -> Result<ScoreTable, ScoreProblem> {
    let d = dir(test);
    fs::write(d.join(txt_name(0)), bytes).unwrap();
    HighScoreFiles::new(&d).load(0)
}

#[test]
fn the_reader_refuses_a_broken_txt_at_its_line() {
    let ok = with_line(2, "Іван\t911234567818\t830000000060\t810000000080\t5\t6\t1-01-27");
    assert!(load_text("refuse-ok", ok.as_bytes()).is_ok(), "the base case reads");
    let cases: Vec<(&str, Vec<u8>, usize)> = vec![
        ("signature", with_line(1, "KOMERSANT SCORES").into_bytes(), 1),
        ("fields", with_line(3, "a\t000000000000\t000000000000\t000000000000\t0\t0").into_bytes(), 3),
        ("extra-field", with_line(3, "a\t000000000000\t000000000000\t000000000000\t0\t0\tx\ty").into_bytes(), 3),
        ("hex-short", with_line(4, "a\t00000000000\t000000000000\t000000000000\t0\t0\tx").into_bytes(), 4),
        ("hex-sign", with_line(4, "a\t+00000000000\t000000000000\t000000000000\t0\t0\tx").into_bytes(), 4),
        ("time", with_line(5, "a\t000000000000\t000000000000\t000000000000\t2147483648\t0\tx").into_bytes(), 5),
        ("score", with_line(6, "a\t000000000000\t000000000000\t000000000000\t0\t65536\tx").into_bytes(), 6),
        ("name-long", with_line(7, "abcdefghijk\t000000000000\t000000000000\t000000000000\t0\t0\tx").into_bytes(), 7),
        ("date-long", with_line(8, "a\t000000000000\t000000000000\t000000000000\t0\t0\t123456789").into_bytes(), 8),
        ("bidi", with_line(9, "a\u{202e}b\t000000000000\t000000000000\t000000000000\t0\t0\tx").into_bytes(), 9),
        ("escape", with_line(10, "a\u{1b}[2J\t000000000000\t000000000000\t000000000000\t0\t0\tx").into_bytes(), 10),
        ("cr", with_line(11, "a\t000000000000\t000000000000\t000000000000\t0\t0\tx\r").into_bytes(), 11),
        ("wide", with_line(12, "漢\t000000000000\t000000000000\t000000000000\t0\t0\tx").into_bytes(), 12),
        ("rows-short", with_line(16, "").trim_end().to_string().into_bytes(), 16),
        ("no-final-newline", with_line(16, "a\t000000000000\t000000000000\t000000000000\t0\t0\tx").trim_end().to_string().into_bytes(), 17),
        ("rows-long", (with_line(16, "a\t000000000000\t000000000000\t000000000000\t0\t0\tx") + "x\n").into_bytes(), 17),
        ("utf8", [b"KOMERSANT SCORES 1\n\xff".as_slice()].concat(), 2),
        ("over-cap", vec![b'a'; 4097], 0),
    ];
    for (case, bytes, line) in cases {
        assert_eq!(load_text(case, &bytes), Err(ScoreProblem::BadFormat { line }), "{case}");
    }
}

#[test]
fn every_character_a_rec_gives_is_a_score_character() {
    for half in 0..2u16 {
        let mut bytes = vec![0u8; 660];
        for r in 0..15 {
            bytes[r * 44] = 10;
            for k in 0..10 {
                bytes[r * 44 + 1 + k] = ((half * 150 + (r * 10 + k) as u16) % 256) as u8;
            }
        }
        let d = dir(&format!("rec-chars-{half}"));
        fs::write(d.join(file_name(0)), &bytes).unwrap();
        for r in HighScoreFiles::new(&d).load(0).unwrap().rows {
            assert!(r.name.chars().all(is_score_char), "{:?}", r.name);
        }
    }
    for c in ['\t', '\n', '\r', '\u{1b}', '\u{202e}', '\u{2066}', '\u{feff}', '漢', '😀'] {
        assert!(!is_score_char(c), "{c:?}");
    }
}

#[test]
fn a_table_the_reader_would_refuse_is_not_written() {
    let d = dir("bad-text");
    let files = HighScoreFiles::new(&d);
    for (r, field, edit) in [(2, "name", "a\tb"), (5, "name", "abcdefghijk"), (6, "date", "1-01-27\u{202e}"), (7, "date", "123456789")] {
        let mut t = table();
        if field == "name" {
            t.rows[r].name = edit.into();
        } else {
            t.rows[r].date = edit.into();
        }
        assert_eq!(files.save(0, &t), Err(SaveProblem::BadText { row: r, field }), "{edit:?}");
    }
    assert!(entries(&d).is_empty());
}

#[cfg(unix)]
#[test]
fn a_write_failure_is_reported_and_keeps_the_old_file() {
    let d = dir("read-only");
    let files = HighScoreFiles::new(&d);
    files.save(1, &table()).unwrap();
    let before = fs::read(d.join(txt_name(1))).unwrap();
    fs::set_permissions(&d, fs::Permissions::from_mode(0o555)).unwrap();
    let got = files.save(1, &ScoreTable::empty());
    fs::set_permissions(&d, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(got, Err(SaveProblem::Unwritable));
    assert_eq!(fs::read(d.join(txt_name(1))).unwrap(), before);
    assert_eq!(entries(&d), ["COMERS01.TXT"], "no temp file left");
    assert_eq!(files.save(2, &table()), Ok(()), "a writable folder again");
}

#[test]
fn a_refused_txt_is_set_aside_and_the_year_saved() {
    let d = dir("set-aside");
    let files = HighScoreFiles::new(&d);
    fs::write(d.join(txt_name(4)), "first damaged").unwrap();
    files.save(4, &table()).unwrap();
    fs::write(d.join(txt_name(4)), "second damaged").unwrap();
    files.save(4, &table()).unwrap();
    assert_eq!(entries(&d), ["COMERS04.TXT", "COMERS04.TXT.bad", "COMERS04.TXT.bad.1"]);
    assert_eq!(fs::read_to_string(d.join("COMERS04.TXT.bad")).unwrap(), "first damaged");
    assert_eq!(fs::read_to_string(d.join("COMERS04.TXT.bad.1")).unwrap(), "second damaged");
    assert_eq!(files.load(4), Ok(table()));
}

#[test]
fn a_symlink_is_set_aside_and_never_written_through() {
    let outside = dir("outside");
    fs::write(outside.join("victim"), "keep me").unwrap();
    let d = dir("symlink");
    link_file(outside.join("victim"), d.join(txt_name(5)));
    HighScoreFiles::new(&d).save(5, &table()).unwrap();
    assert_eq!(fs::read_to_string(outside.join("victim")).unwrap(), "keep me");
    assert!(fs::symlink_metadata(d.join("COMERS05.TXT.bad")).unwrap().file_type().is_symlink());
    assert!(fs::symlink_metadata(d.join(txt_name(5))).unwrap().file_type().is_file());
    assert_eq!(HighScoreFiles::new(&d).load(5), Ok(table()));
}

#[test]
fn a_symlink_to_a_good_table_is_set_aside_too() {
    let outside = dir("outside-good");
    HighScoreFiles::new(&outside).save(5, &ScoreTable::empty()).unwrap();
    let before = fs::read(outside.join(txt_name(5))).unwrap();
    let d = dir("symlink-good");
    link_file(outside.join(txt_name(5)), d.join(txt_name(5)));
    assert_eq!(HighScoreFiles::new(&d).load(5), Ok(ScoreTable::empty()), "the reader follows it and accepts the table");
    HighScoreFiles::new(&d).save(5, &table()).unwrap();
    assert!(fs::symlink_metadata(d.join("COMERS05.TXT.bad")).unwrap().file_type().is_symlink(), "the link is set aside");
    assert_eq!(fs::read(outside.join(txt_name(5))).unwrap(), before);
    assert_eq!(HighScoreFiles::new(&d).load(5), Ok(table()));
}

#[test]
fn a_symlink_at_the_temp_name_is_never_written_through() {
    let outside = dir("outside-temp");
    fs::write(outside.join("victim"), "keep me").unwrap();
    let d = dir("temp-symlink");
    link_file(outside.join("victim"), d.join(".COMERS02.TXT.tmp"));
    assert_eq!(HighScoreFiles::new(&d).save(2, &table()), Ok(()));
    assert_eq!(fs::read_to_string(outside.join("victim")).unwrap(), "keep me");
    assert_eq!(entries(&outside), ["victim"]);
    assert_eq!(entries(&d), ["COMERS02.TXT"], "the link is gone");
    assert_eq!(HighScoreFiles::new(&d).load(2), Ok(table()));
}

#[test]
fn a_temp_left_by_a_killed_save_does_not_block_the_next() {
    let d = dir("stale-temp");
    let files = HighScoreFiles::new(&d);
    files.save(3, &ScoreTable::empty()).unwrap();
    fs::write(d.join(".COMERS03.TXT.tmp"), "half a table").unwrap();
    assert_eq!(files.save(3, &table()), Ok(()));
    assert_eq!(entries(&d), ["COMERS03.TXT"], "the stale temp is gone");
    assert_eq!(files.load(3), Ok(table()));
}

#[test]
fn an_entry_at_the_temp_name_that_cannot_be_removed_is_set_aside() {
    let d = dir("temp-dir");
    let files = HighScoreFiles::new(&d);
    fs::create_dir(d.join(".COMERS08.TXT.tmp")).unwrap();
    assert_eq!(files.save(8, &table()), Ok(()));
    fs::create_dir(d.join(".COMERS08.TXT.tmp")).unwrap();
    assert_eq!(files.save(8, &table()), Ok(()));
    assert_eq!(entries(&d), [".COMERS08.TXT.tmp.bad", ".COMERS08.TXT.tmp.bad.1", "COMERS08.TXT"]);
    assert!(d.join(".COMERS08.TXT.tmp.bad").is_dir());
    assert_eq!(files.load(8), Ok(table()));
}

#[cfg(target_os = "macos")]
#[test]
fn the_temp_file_is_removed_after_a_failed_write() {
    let d = dir("locked");
    let files = HighScoreFiles::new(&d);
    files.save(9, &ScoreTable::empty()).unwrap();
    let before = fs::read(d.join(txt_name(9))).unwrap();
    assert!(Command::new("chflags").arg("uchg").arg(d.join(txt_name(9))).status().unwrap().success());
    let got = files.save(9, &table());
    let left = entries(&d);
    assert!(Command::new("chflags").arg("nouchg").arg(d.join(txt_name(9))).status().unwrap().success());
    assert_eq!(got, Err(SaveProblem::Unwritable));
    assert_eq!(left, ["COMERS09.TXT"], "no temp file left");
    assert_eq!(fs::read(d.join(txt_name(9))).unwrap(), before);
}

#[cfg(windows)]
#[test]
fn the_temp_file_is_removed_after_a_failed_rename_over_a_held_file() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = dir("held");
    let files = HighScoreFiles::new(&d);
    files.save(9, &ScoreTable::empty()).unwrap();
    let before = fs::read(d.join(txt_name(9))).unwrap();
    const FILE_SHARE_READ: u32 = 1;
    let held = fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(d.join(txt_name(9))).unwrap();
    let got = files.save(9, &table());
    let left = entries(&d);
    drop(held);
    assert_eq!(got, Err(SaveProblem::Unwritable));
    assert_eq!(left, ["COMERS09.TXT"], "no temp file left");
    assert_eq!(fs::read(d.join(txt_name(9))).unwrap(), before);
}

#[cfg(unix)]
const OVER_LIMIT_CHILD: &str = "KOMERSANT_OVER_LIMIT_DIR";

#[cfg(unix)]
#[test]
fn the_temp_file_is_removed_after_a_write_over_the_size_limit() {
    if let Some(d) = std::env::var_os(OVER_LIMIT_CHILD) {
        assert_eq!(HighScoreFiles::new(Path::new(&d)).save(7, &table()), Err(SaveProblem::Unwritable));
        return;
    }
    let d = dir("over-limit");
    HighScoreFiles::new(&d).save(7, &ScoreTable::empty()).unwrap();
    let before = fs::read(d.join(txt_name(7))).unwrap();
    let me = std::env::current_exe().unwrap();
    let out = Command::new("/bin/sh")
        .args(["-c", "trap '' XFSZ; ulimit -f 0; exec \"$0\" \"$@\""])
        .arg(me)
        .args(["--exact", "the_temp_file_is_removed_after_a_write_over_the_size_limit", "--test-threads=1"])
        .env(OVER_LIMIT_CHILD, &d)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "child failed: {stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("test result: ok. 1 passed"), "the child ran no test: {stdout}");
    assert_eq!(entries(&d), ["COMERS07.TXT"], "no temp file left");
    assert_eq!(fs::read(d.join(txt_name(7))).unwrap(), before);
}

#[test]
fn a_directory_or_a_fifo_is_set_aside_without_blocking() {
    let d = dir("not-a-file");
    fs::create_dir(d.join(txt_name(6))).unwrap();
    let tables: &'static [u8] = if cfg!(unix) { &[6, 7] } else { &[6] };
    #[cfg(unix)]
    assert!(Command::new("mkfifo").arg(d.join(txt_name(7))).status().unwrap().success());
    let (tx, rx) = mpsc::channel();
    let dd = d.clone();
    thread::spawn(move || {
        let files = HighScoreFiles::new(&dd);
        tx.send(tables.iter().map(|&n| files.save(n, &table())).collect::<Vec<_>>()).unwrap();
    });
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).expect("save blocked"), vec![Ok(()); tables.len()]);
    let want: Vec<String> = tables.iter().flat_map(|&n| [txt_name(n), format!("{}.bad", txt_name(n))]).collect();
    assert_eq!(entries(&d), want);
    assert!(fs::metadata(d.join("COMERS06.TXT.bad")).unwrap().is_dir());
}

#[test]
fn a_good_txt_is_replaced() {
    let d = dir("replace");
    let files = HighScoreFiles::new(&d);
    files.save(8, &ScoreTable::empty()).unwrap();
    files.save(8, &table()).unwrap();
    assert_eq!(entries(&d), ["COMERS08.TXT"]);
    assert_eq!(files.load(8), Ok(table()));
}

#[test]
fn data_is_unchanged() {
    let out = Command::new("git").args(["status", "--porcelain", "--", "."]).current_dir(data()).output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");
}

#[test]
fn every_time_and_score_reads_back() {
    let d = dir("time-extremes");
    let files = HighScoreFiles::new(&d);
    let mut t = table();
    for (r, (time, score)) in [(i32::MIN, 0), (i32::MAX, u16::MAX), (-1, 1), (0, 0)].into_iter().enumerate() {
        t.rows[r].time = time;
        t.rows[r].score = score;
    }
    files.save(1, &t).unwrap();
    assert_eq!(files.load(1).unwrap(), t);
}

#[test]
fn the_first_save_makes_the_missing_levels_below_the_base() {
    let base = dir("missing-levels");
    let d = base.join("share/komersant");
    let files = HighScoreFiles::with_shipped_below(&base, "share/komersant");
    assert_eq!(files.load(0), HighScoreFiles::new(data()).load(0), "the shipped table");
    assert!(!base.join("share").exists(), "a load makes no folder");
    files.save(1, &table()).unwrap();
    assert_eq!(entries(&d), ["COMERS01.TXT"]);
    assert_eq!(HighScoreFiles::new(&d).load(1), Ok(table()));
}

#[test]
fn the_base_is_never_made() {
    let d = dir("no-base");
    let base = d.join("home");
    assert_eq!(HighScoreFiles::with_shipped_below(&base, "share/komersant").save(1, &table()), Err(SaveProblem::Unwritable));
    assert_eq!(HighScoreFiles::with_shipped(base.join("komersant")).save(1, &table()), Err(SaveProblem::Unwritable));
    assert!(entries(&d).is_empty(), "nothing made");
    fs::create_dir(&base).unwrap();
    HighScoreFiles::with_shipped(base.join("komersant")).save(1, &table()).unwrap();
    assert_eq!(entries(&base.join("komersant")), ["COMERS01.TXT"], "only the named folder is made");
}

#[test]
fn a_symlink_where_the_folder_goes_is_refused() {
    let outside = dir("folder-link-target");
    let d = dir("folder-link");
    link_dir(&outside, d.join("komersant"));
    for form in ["komersant", "komersant/", "komersant/.", "./komersant/./"] {
        assert_eq!(HighScoreFiles::new(d.join(form)).save(1, &table()), Err(SaveProblem::Unwritable), "{form}");
        assert_eq!(HighScoreFiles::with_shipped_below(&d, form).save(1, &table()), Err(SaveProblem::Unwritable), "{form} below the base");
    }
    link_dir(&outside, d.join("share"));
    assert_eq!(HighScoreFiles::with_shipped_below(&d, "share/komersant").save(1, &table()), Err(SaveProblem::Unwritable), "a link at a level");
    link_dir(outside.join("made"), d.join("dangling"));
    assert_eq!(HighScoreFiles::new(d.join("dangling")).save(1, &table()), Err(SaveProblem::Unwritable), "a dangling link");
    #[cfg(windows)]
    {
        let made = Command::new("cmd").arg("/C").arg("mklink").arg("/J").arg(d.join("junction")).arg(&outside).output().unwrap();
        assert!(made.status.success(), "mklink /J: {}", String::from_utf8_lossy(&made.stderr));
        assert_eq!(HighScoreFiles::new(d.join("junction")).save(1, &table()), Err(SaveProblem::Unwritable), "a junction");
    }
    assert!(entries(&outside).is_empty(), "nothing written or made through a link");
    fs::write(d.join("file"), "keep me").unwrap();
    assert_eq!(HighScoreFiles::new(d.join("file")).save(1, &table()), Err(SaveProblem::Unwritable));
    assert_eq!(fs::read_to_string(d.join("file")).unwrap(), "keep me");
}

#[test]
fn a_link_at_the_base_is_followed() {
    let real = dir("base-real");
    let d = dir("base-link");
    link_dir(&real, d.join("home"));
    HighScoreFiles::with_shipped_below(d.join("home"), "share/komersant").save(1, &table()).unwrap();
    assert_eq!(entries(&real.join("share/komersant")), ["COMERS01.TXT"]);
}
