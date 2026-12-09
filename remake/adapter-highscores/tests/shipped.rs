use adapter_highscores::{file_name, txt_name, HighScoreFiles, SHIPPED_PLAYERS};
use app::ports::{HighScoreRepository, ScoreProblem};
use domain::high_scores::{ScoreRow, ScoreTable, ShippedPlayer};
use domain::real48::Real48;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/rada-1991")
}

fn game_dir(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("adapter-highscores-shipped-{test}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn shipped(n: u8) -> ScoreTable {
    HighScoreFiles::new(data()).load(n).unwrap()
}

fn unmarked(mut t: ScoreTable) -> ScoreTable {
    t.rows.iter_mut().for_each(|r| r.shipped = None);
    t
}

fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap()).map(|e| (e.file_name().into_string().unwrap(), fs::read(e.path()).unwrap())).collect();
    files.sort();
    files
}

#[test]
fn a_folder_with_no_score_files_reads_the_ten_shipped_tables() {
    let d = game_dir("empty");
    let files = HighScoreFiles::with_shipped(&d);
    for n in 0..10 {
        let table = files.load(n).unwrap();
        assert_ne!(table, ScoreTable::empty(), "table {n}");
        assert_eq!(table, shipped(n), "table {n}");
    }
}

#[test]
fn a_table_file_in_the_folder_wins_over_the_shipped_one() {
    let d = game_dir("local");
    fs::copy(data().join(file_name(1)), d.join(file_name(0))).unwrap();
    let mut own = ScoreTable::empty();
    own.rows[0].name = "Іван".into();
    HighScoreFiles::new(&d).save(2, &own).unwrap();
    let files = HighScoreFiles::with_shipped(&d);
    assert_eq!(files.load(0).map(unmarked), Ok(unmarked(shipped(1))), "the folder's .REC");
    assert_eq!(files.load(2), Ok(own), "the folder's .TXT");
    assert_eq!(files.load(3), Ok(shipped(3)), "a table with no file of its own");
}

#[test]
fn a_refused_file_in_the_folder_is_not_replaced_by_the_shipped_table() {
    let d = game_dir("refused");
    fs::write(d.join(txt_name(0)), "not a table\n").unwrap();
    fs::write(d.join(file_name(1)), [0u8; 10]).unwrap();
    let files = HighScoreFiles::with_shipped(&d);
    assert_eq!(files.load(0), Err(ScoreProblem::BadFormat { line: 1 }));
    assert_eq!(files.load(1), Err(ScoreProblem::BadSize(10)));
}

#[test]
fn a_save_writes_only_the_folder_and_keeps_the_shipped_rows() {
    let d = game_dir("save");
    let before = snapshot(&data());
    let files = HighScoreFiles::with_shipped(&d);
    let mut table = files.load(0).unwrap();
    table.rows[14].name = "Іван".into();
    files.save(0, &table).unwrap();
    assert_eq!(snapshot(&data()), before, "data/rada-1991/ is unchanged");
    assert_eq!(HighScoreFiles::new(&d).load(0), Ok(table.clone()), "the folder's own COMERS00.TXT");
    assert_eq!(table.rows[..14], shipped(0).rows[..14], "with the shipped rows");
    assert_eq!(files.load(0), Ok(table));
    assert_eq!(files.load(1), Ok(shipped(1)), "table 1 still falls back");
}

#[test]
fn without_the_fallback_a_missing_table_is_empty() {
    let d = game_dir("none");
    assert_eq!(HighScoreFiles::new(&d).load(0), Ok(ScoreTable::empty()), "new() has no fallback");
}

#[test]
fn the_position_table_has_one_entry_per_shipped_real_row() {
    for n in 0..10 {
        let real: Vec<bool> = shipped(n).rows.iter().map(ScoreRow::is_entry).collect();
        let players = SHIPPED_PLAYERS[usize::from(n)].len();
        assert_eq!(real, (0..15).map(|k| k < players).collect::<Vec<_>>(), "table {n}");
    }
}

fn marks(files: &HighScoreFiles, n: u8) -> Vec<Option<ShippedPlayer>> {
    files.load(n).unwrap().rows.iter().map(|r| r.shipped).collect()
}

#[test]
fn every_shipped_real_row_is_marked_with_its_player_wherever_it_is_stored() {
    let d = game_dir("marks");
    let fallback = HighScoreFiles::with_shipped(&d);
    let mut spellings = std::collections::BTreeMap::new();
    for n in 0..10 {
        let table = shipped(n);
        HighScoreFiles::new(&d).save(n, &table).unwrap();
        let in_place = marks(&HighScoreFiles::new(data()), n);
        assert_eq!(marks(&fallback, n), in_place, "table {n} through the fallback");
        assert_eq!(marks(&HighScoreFiles::new(&d), n), in_place, "table {n} from the .TXT");
        for (row, mark) in table.rows.iter().zip(&in_place) {
            assert_eq!(mark.is_some(), row.is_entry(), "table {n} {:?}", row.name);
            if let Some(p) = mark {
                spellings.entry(format!("{p:?}")).or_insert_with(BTreeSet::new).insert(row.name.clone());
            }
        }
    }
    let names = |p: &str| spellings[p].iter().cloned().collect::<Vec<_>>();
    assert_eq!(names("Roman"), ["roma"]);
    assert_eq!(names("Boris"), ["BORIS"]);
    assert_eq!(names("Vitalii"), ["vit"]);
    let viktor = names("Viktor");
    assert!(viktor.len() == 3 && viktor.contains(&"Viktor".to_string()) && viktor.iter().all(|v| v.chars().count() == 6), "{viktor:?}");
    let all: Vec<_> = (0..10).flat_map(|n| marks(&HighScoreFiles::new(data()), n)).flatten().collect();
    let per = |p| all.iter().filter(|&&q| q == p).count();
    use ShippedPlayer::*;
    assert_eq!([per(Roman), per(Viktor), per(Boris), per(Vitalii)], [34, 17, 1, 6]);
}

#[test]
fn a_players_row_with_a_shipped_name_is_shown_as_typed() {
    let d = game_dir("typed");
    let before = snapshot(&data());
    let files = HighScoreFiles::with_shipped(&d);
    let mut table = files.load(0).unwrap();
    let mine = ScoreRow { name: "roma".into(), score: 250, time: 2352, date: "8-12-26".into(), shipped: None, ..table.rows[0].clone() };
    assert_eq!(table.insert(mine), 3);
    files.save(0, &table).unwrap();
    let read = files.load(0).unwrap();
    assert_eq!((read.rows[2].name.as_str(), read.rows[2].shipped), ("roma", None));
    assert_eq!(read.rows[0].shipped, Some(ShippedPlayer::Roman));
    assert_eq!(read.rows.iter().filter(|r| r.shipped.is_some()).count(), 12, "the 12 shipped rows, none dropped");
    assert_eq!(snapshot(&data()), before, "data/rada-1991/ is unchanged");
}

#[test]
fn a_row_with_one_field_changed_is_not_marked() {
    let d = game_dir("changed");
    let flip = |x: Real48| {
        let mut b = x.to_bytes();
        b[2] ^= 1;
        Real48::from_bytes(b)
    };
    let changes: [(&str, fn(&mut ScoreRow, &dyn Fn(Real48) -> Real48)); 7] = [
        ("name", |r, _| r.name = "romb".into()),
        ("grobl", |r, f| r.grobl = f(r.grobl)),
        ("land", |r, f| r.land = f(r.land)),
        ("oil", |r, f| r.oil = f(r.oil)),
        ("time", |r, _| r.time += 1),
        ("score", |r, _| r.score += 1),
        ("date", |r, _| r.date = "25-12-92".into()),
    ];
    for (field, change) in changes {
        let mut table = shipped(0);
        change(&mut table.rows[0], &flip);
        HighScoreFiles::new(&d).save(0, &table).unwrap();
        let read = HighScoreFiles::new(&d).load(0).unwrap();
        assert_eq!(read.rows[0].shipped, None, "{field}");
        assert_eq!(read.rows[1].shipped, Some(ShippedPlayer::Viktor), "{field}: the row beside it");
    }
}

#[test]
fn shipped_rows_stored_under_another_table_number_are_not_marked() {
    let d = game_dir("other-table");
    fs::copy(data().join(file_name(0)), d.join(file_name(1))).unwrap();
    fs::copy(data().join(file_name(0)), d.join(file_name(0))).unwrap();
    let files = HighScoreFiles::new(&d);
    assert!(files.load(1).unwrap().rows.iter().all(|r| r.shipped.is_none()), "table 0's rows as table 1");
    assert_eq!(marks(&files, 0), marks(&HighScoreFiles::new(data()), 0), "the same file as table 0");
}
