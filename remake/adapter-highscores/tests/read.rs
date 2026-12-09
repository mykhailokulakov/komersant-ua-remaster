use adapter_highscores::{file_name, HighScoreFiles};
use app::ports::{HighScoreRepository, ScoreProblem};
use domain::high_scores::ScoreTable;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::{
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    sync::{mpsc, Arc},
    thread,
    time::Duration,
};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rada-1991")
}

fn cp866_name(file: &[u8], row: usize) -> String {
    let rec = &file[row * 44..];
    let cp866 = |b: u8| match b {
        0x80..=0xAF => char::from_u32(0x410 + u32::from(b - 0x80)).unwrap(),
        0xE0..=0xEF => char::from_u32(0x440 + u32::from(b - 0xE0)).unwrap(),
        b' '..=b'~' => char::from(b),
        _ => panic!("row {row}: byte {b:02X} is not a letter"),
    };
    rec[1..=usize::from(rec[0])].iter().map(|&b| cp866(b)).collect()
}

fn dir_with(test: &str, bytes: Option<&[u8]>) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("adapter-highscores-{test}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    if let Some(b) = bytes {
        fs::write(dir.join("COMERS00.REC"), b).unwrap();
    }
    dir
}

#[test]
fn comers00_gives_the_twelve_rows_and_three_empty_rows_of_checklist_s9() {
    let file = fs::read(data().join("COMERS00.REC")).unwrap();
    let (n2, n6, n12) = (cp866_name(&file, 1), cp866_name(&file, 5), cp866_name(&file, 11));
    assert!(n2.chars().all(|c| ('\u{410}'..='\u{44f}').contains(&c)), "{n2:?}");
    assert!(n6.ends_with('p') && n6.chars().filter(char::is_ascii).count() == 1, "{n6:?}");
    let s9: [(&str, i64, i64, i64, i32, u16, &str); 12] = [
        ("roma", 61434, 19, 1097, 2352, 291, "24-12-92"),
        (&n2, 111712, 6, 35, 3005, 266, "30-12-92"),
        ("BORIS", -13224, 2170, 41, 2432, 216, "18-12-92"),
        ("roma", 369660, 6, 3, 2069, 207, "24-12-92"),
        ("roma", 42177, 3, 100, 2573, 202, "19-12-92"),
        (&n6, 14374, 994, 73, 2135, 201, "2-01-93"),
        ("vit", -2765, 170, 72, 2605, 198, "31-12-92"),
        ("roma", 33434, 1, 3195, 2137, 176, "18-12-92"),
        ("roma", 73812, 60, 69, 2331, 176, "24-12-92"),
        ("Viktor", 8710, 4, 2396, 3182, 168, "31-12-92"),
        ("Viktor", 13848, 10, 14, 2425, 167, "31-12-92"),
        (&n12, 1196, 161, 9, 2301, 139, "30-12-92"),
    ];
    let table = HighScoreFiles::new(data()).load(0).unwrap();
    for (row, want) in table.rows.iter().zip(s9) {
        let whole = |r: domain::real48::Real48| r.to_f64().round() as i64;
        let got = (
            row.name.as_str(),
            whole(row.grobl),
            whole(row.land),
            whole(row.oil),
            row.time,
            row.score,
            row.date.as_str(),
        );
        assert_eq!(got, want);
    }
    assert_eq!(table.rows[12..], ScoreTable::empty().rows[12..]);
}

#[test]
fn a_name_with_a_terminal_escape_comes_out_with_no_control_character() {
    let mut bytes = fs::read(data().join("COMERS00.REC")).unwrap();
    let name = b"\x1b]0;pwned\x07";
    bytes[0] = name.len() as u8;
    bytes[1..=name.len()].copy_from_slice(name);
    let table = HighScoreFiles::new(dir_with("escape", Some(&bytes)))
        .load(0)
        .unwrap();
    let got = &table.rows[0].name;
    assert_eq!(got.chars().count(), 10);
    assert!(!got.chars().any(char::is_control), "{got:?}");
}

#[test]
fn file_name_pads_the_table_number_to_two_digits() {
    assert_eq!(
        [file_name(0), file_name(9), file_name(10)],
        ["COMERS00.REC", "COMERS09.REC", "COMERS10.REC"]
    );
}

#[test]
fn file_name_is_the_exact_name_of_the_shipped_files() {
    let names: Vec<_> = fs::read_dir(data()).unwrap().map(|e| e.unwrap().file_name()).collect();
    for n in [0, 9] {
        let want = file_name(n);
        assert!(names.iter().any(|f| f.as_encoded_bytes() == want.as_bytes()), "{want} is not an entry of data/rada-1991/: {names:?}");
    }
}

#[test]
fn a_missing_file_gives_the_empty_table() {
    assert_eq!(
        HighScoreFiles::new(dir_with("missing", None)).load(0),
        Ok(ScoreTable::empty())
    );
}

#[test]
fn the_empty_table_has_rule_11_rows() {
    for row in ScoreTable::empty().rows {
        assert_eq!(
            (row.name.as_str(), row.time, row.score, row.date.as_str()),
            ("**********", 0, 0, "DD-MM-YY")
        );
        assert_eq!(
            [row.grobl, row.land, row.oil].map(|r| r.to_bytes()),
            [[0; 6]; 3]
        );
    }
}

#[test]
fn a_file_of_the_wrong_size_is_refused() {
    for (size, got) in [(0, 0), (659, 659), (661, 661), (100_000, 661)] {
        let files = HighScoreFiles::new(dir_with(&format!("size-{size}"), Some(&vec![0; size])));
        assert_eq!(
            files.load(0),
            Err(ScoreProblem::BadSize(got)),
            "{size} bytes"
        );
    }
}

#[test]
fn a_length_byte_over_its_field_refuses_the_file() {
    let mut bytes = fs::read(data().join("COMERS00.REC")).unwrap();
    bytes[44 * 3 + 0x23] = 9;
    let files = HighScoreFiles::new(dir_with("date-length", Some(&bytes)));
    assert_eq!(
        files.load(0),
        Err(ScoreProblem::BadText {
            row: 3,
            field: "date",
            len: 9
        })
    );
}

#[test]
fn a_file_that_is_not_regular_is_refused() {
    let dir = dir_with("not-regular", None);
    #[cfg(unix)]
    std::os::unix::fs::symlink("/dev/zero", dir.join(file_name(0))).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(&dir, dir.join(file_name(0))).unwrap();
    fs::create_dir(dir.join(file_name(1))).unwrap();
    let files = HighScoreFiles::new(dir);
    assert_eq!(files.load(0), Err(ScoreProblem::NotAFile));
    assert_eq!(files.load(1), Err(ScoreProblem::NotAFile));
}

#[cfg(unix)]
fn mkfifo(path: &Path) {
    assert!(Command::new("mkfifo").arg(path).status().unwrap().success());
}

#[cfg(unix)]
fn within_5_s<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || tx.send(f()));
    rx.recv_timeout(Duration::from_secs(5))
        .expect("load blocked for over 5 s")
}

#[cfg(unix)]
#[test]
fn a_fifo_and_a_symlink_to_a_fifo_are_refused_without_blocking() {
    let dir = dir_with("fifo", None);
    mkfifo(&dir.join(file_name(0)));
    mkfifo(&dir.join("target.fifo"));
    std::os::unix::fs::symlink(dir.join("target.fifo"), dir.join(file_name(1))).unwrap();
    let got = within_5_s(move || {
        let files = HighScoreFiles::new(dir);
        (files.load(0), files.load(1))
    });
    assert_eq!(
        got,
        (Err(ScoreProblem::NotAFile), Err(ScoreProblem::NotAFile))
    );
}

#[cfg(unix)]
#[test]
fn a_fifo_swapped_in_during_loads_never_blocks() {
    let dir = dir_with("swap", None);
    let file = dir.join(file_name(0));
    fs::write(
        dir.join("regular"),
        fs::read(data().join("COMERS00.REC")).unwrap(),
    )
    .unwrap();
    mkfifo(&dir.join("fifo"));
    let stop = Arc::new(AtomicBool::new(false));
    let swapper = {
        let (dir, file, stop) = (dir.clone(), file.clone(), stop.clone());
        thread::spawn(move || {
            for i in 0.. {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                let from = if i % 2 == 0 { "regular" } else { "fifo" };
                let tmp = dir.join(format!("tmp{i}"));
                fs::hard_link(dir.join(from), &tmp).unwrap();
                fs::rename(&tmp, &file).unwrap();
            }
        })
    };
    let started = std::time::Instant::now();
    let odd = within_5_s(move || {
        let files = HighScoreFiles::new(dir);
        let mut odd = vec![];
        while started.elapsed() < Duration::from_secs(2) {
            match files.load(0) {
                Ok(_) | Err(ScoreProblem::NotAFile) => {}
                other => odd.push(other),
            }
        }
        odd
    });
    stop.store(true, Ordering::Relaxed);
    swapper.join().unwrap();
    assert_eq!(odd, vec![]);
}
