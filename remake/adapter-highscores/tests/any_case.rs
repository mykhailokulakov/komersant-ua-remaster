use adapter_highscores::HighScoreFiles;
use app::ports::HighScoreRepository;
use domain::high_scores::ScoreTable;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rada-1991")
}

fn dir(test: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("komersant-any-case-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn case_sensitive(d: &Path) -> bool {
    fs::write(d.join("probe"), "").unwrap();
    let sensitive = !d.join("PROBE").exists();
    fs::remove_file(d.join("probe")).unwrap();
    assert!(sensitive || !cfg!(target_os = "linux"), "{d:?} ignores letter case on Linux");
    sensitive
}

fn entries(d: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

fn shipped(n: u8) -> ScoreTable {
    let mut t = HighScoreFiles::new(data()).load(n).unwrap();
    t.rows.iter_mut().for_each(|r| r.shipped = None);
    t
}

fn file_bytes(kind: &str, n: u8) -> Vec<u8> {
    if kind == "REC" {
        return fs::read(data().join(format!("COMERS0{n}.REC"))).unwrap();
    }
    let d = dir(&format!("txt-of-{n}-{:?}", std::thread::current().id()));
    HighScoreFiles::new(&d).save(0, &shipped(n)).unwrap();
    let bytes = fs::read(d.join("COMERS00.TXT")).unwrap();
    fs::remove_dir_all(&d).unwrap();
    bytes
}

fn saved_table() -> ScoreTable {
    let mut t = shipped(0);
    t.rows.swap(0, 1);
    t
}

#[test]
fn a_lower_or_mixed_case_name_is_read_and_a_save_keeps_its_name() {
    for kind in ["TXT", "REC"] {
        for name in [format!("comers01.{}", kind.to_lowercase()), format!("Comers01.{}", kind.to_lowercase())] {
            let d = dir(&format!("one-{name}"));
            if !case_sensitive(&d) {
                continue;
            }
            fs::write(d.join(&name), file_bytes(kind, 0)).unwrap();
            let files = HighScoreFiles::new(&d);
            assert_eq!(files.load(1), Ok(shipped(0)), "{name} is read");
            files.save(1, &saved_table()).unwrap();
            let want: Vec<String> = if kind == "TXT" { vec![name.clone()] } else { vec!["COMERS01.TXT".into(), name.clone()] };
            assert_eq!(entries(&d), want, "{name}: the save's name");
            assert_eq!(files.load(1), Ok(saved_table()), "{name}: the saved table is read back");
            if kind == "REC" {
                assert_eq!(fs::read(d.join(&name)).unwrap(), file_bytes("REC", 0), "{name} is never written");
            }
            fs::remove_dir_all(&d).unwrap();
        }
    }
}

#[test]
fn of_names_differing_only_in_case_the_rule_picks_one() {
    for kind in ["TXT", "REC"] {
        let [upper, mixed, lower] = [format!("COMERS01.{kind}"), format!("Comers01.{}", kind.to_lowercase()), format!("comers01.{}", kind.to_lowercase())];
        let d = dir(&format!("two-{kind}"));
        if !case_sensitive(&d) {
            continue;
        }
        fs::write(d.join(&upper), file_bytes(kind, 0)).unwrap();
        fs::write(d.join(&mixed), file_bytes(kind, 5)).unwrap();
        fs::write(d.join(&lower), file_bytes(kind, 9)).unwrap();
        let files = HighScoreFiles::new(&d);
        assert!(shipped(0) != shipped(5) && shipped(5) != shipped(9), "three different tables");
        assert_eq!(files.load(1), Ok(shipped(0)), "{upper} wins");
        fs::remove_file(d.join(&upper)).unwrap();
        assert_eq!(files.load(1), Ok(shipped(5)), "{mixed} before {lower}");
        files.save(1, &saved_table()).unwrap();
        assert_eq!(files.load(1), Ok(saved_table()), "{kind}: the saved table is read back");
        let want: Vec<String> = if kind == "TXT" { vec![mixed.clone(), lower.clone()] } else { vec!["COMERS01.TXT".into(), mixed.clone(), lower.clone()] };
        assert_eq!(entries(&d), want, "{kind}: the folder after the save");
        if kind == "TXT" {
            assert_eq!(fs::read(d.join(&mixed)).unwrap(), {
                let t = dir("saved-txt");
                HighScoreFiles::new(&t).save(0, &saved_table()).unwrap();
                let bytes = fs::read(t.join("COMERS00.TXT")).unwrap();
                fs::remove_dir_all(&t).unwrap();
                bytes
            }, "{mixed} holds the saved table");
        } else {
            assert_eq!(fs::read(d.join(&mixed)).unwrap(), file_bytes(kind, 5), "{mixed} untouched");
        }
        assert_eq!(fs::read(d.join(&lower)).unwrap(), file_bytes(kind, 9), "{lower} untouched");
        fs::remove_dir_all(&d).unwrap();
    }
}

#[test]
fn with_a_rec_only_a_save_writes_comers01_txt() {
    let d = dir("rec-only");
    fs::write(d.join("Comers01.rec"), file_bytes("REC", 0)).unwrap();
    HighScoreFiles::new(&d).save(1, &saved_table()).unwrap();
    assert_eq!(entries(&d), ["COMERS01.TXT", "Comers01.rec"]);
    fs::remove_dir_all(&d).unwrap();
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_listed_still_loads_and_saves() {
    let d = dir("unlisted");
    fs::write(d.join("COMERS01.REC"), file_bytes("REC", 0)).unwrap();
    fs::set_permissions(&d, fs::Permissions::from_mode(0o311)).unwrap();
    let files = HighScoreFiles::new(&d);
    let (loaded, saved) = (files.load(1), files.save(1, &saved_table()));
    fs::set_permissions(&d, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(loaded, Ok(shipped(0)), "the .REC is read");
    assert_eq!(saved, Ok(()), "the save is taken");
    assert_eq!(entries(&d), ["COMERS01.REC", "COMERS01.TXT"]);
    assert_eq!(files.load(1), Ok(saved_table()));
    fs::remove_dir_all(&d).unwrap();
}
