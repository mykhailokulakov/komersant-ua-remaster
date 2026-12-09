use app::ports::{HighScoreRepository, SaveProblem, ScoreProblem};
use domain::high_scores::{is_name_char, ScoreRow, ScoreTable, ShippedPlayer, DATE_MAX, NAME_MAX, TABLE_ROWS};
use domain::real48::Real48;
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};

const SIGNATURE: &str = "KOMERSANT SCORES 1";
const TXT_MAX: u64 = 4096;
const REC_CHARS: &str = "␀☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼ !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~⌂АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмноп░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀рстуфхцчшщъыьэюяЁёЄєЇїЎў°∙·√№¤■\u{a0}";
const SHIPPED_FILES: [&[u8]; 10] = [
    include_bytes!("../../../data/rada-1991/COMERS00.REC"),
    include_bytes!("../../../data/rada-1991/COMERS01.REC"),
    include_bytes!("../../../data/rada-1991/COMERS02.REC"),
    include_bytes!("../../../data/rada-1991/COMERS03.REC"),
    include_bytes!("../../../data/rada-1991/COMERS04.REC"),
    include_bytes!("../../../data/rada-1991/COMERS05.REC"),
    include_bytes!("../../../data/rada-1991/COMERS06.REC"),
    include_bytes!("../../../data/rada-1991/COMERS07.REC"),
    include_bytes!("../../../data/rada-1991/COMERS08.REC"),
    include_bytes!("../../../data/rada-1991/COMERS09.REC"),
];

pub const SHIPPED_PLAYERS: [&[ShippedPlayer]; 10] = {
    use ShippedPlayer::{Boris as B, Roman as R, Viktor as V, Vitalii as Vi};
    [
        &[R, V, B, R, R, V, Vi, R, R, V, V, V],
        &[R, V, R, V, Vi, R, R, V, V],
        &[R, R, R, V, V, Vi, V, R],
        &[R, R, V, V, V, R, R, Vi],
        &[R, R, R, V, R, Vi],
        &[R, R, R, V, Vi],
        &[R, R, R],
        &[R, R, R],
        &[R, R, R],
        &[R],
    ]
};

const BAD_MAX: u32 = 999;

pub struct HighScoreFiles {
    base: PathBuf,
    below: PathBuf,
    dir: PathBuf,
    shipped: bool,
}

impl HighScoreFiles {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        let (base, below) = split(dir.into());
        Self::below(base, below, false)
    }

    pub fn with_shipped(dir: impl Into<PathBuf>) -> Self {
        let (base, below) = split(dir.into());
        Self::below(base, below, true)
    }

    pub fn with_shipped_below(base: impl Into<PathBuf>, below: impl Into<PathBuf>) -> Self {
        Self::below(base.into(), below.into(), true)
    }

    fn below(base: PathBuf, below: PathBuf, shipped: bool) -> Self {
        let below: PathBuf = below.components().filter(|c| *c != Component::CurDir).collect();
        Self { dir: base.join(&below), base, below, shipped }
    }

    fn open_any_case(&self, name: &str) -> Result<Option<File>, ScoreProblem> {
        match find_any_case(&self.dir, name).map_err(|_| ScoreProblem::Unreadable)? {
            Some(found) => open_regular(&self.dir.join(found)),
            None => Ok(None),
        }
    }

    fn load_stored(&self, table_number: u8) -> Result<ScoreTable, ScoreProblem> {
        match self.open_any_case(&txt_name(table_number))? {
            Some(file) => read_txt(file),
            None => match self.open_any_case(&file_name(table_number))? {
                Some(file) => read_rec(file),
                None => Ok(self.load_shipped(table_number)),
            },
        }
    }

    fn load_shipped(&self, table_number: u8) -> ScoreTable {
        match SHIPPED_FILES.get(usize::from(table_number)) {
            Some(bytes) if self.shipped => ScoreTable { rows: rec::parse(bytes).expect("the compiled-in shipped table parses").map(score_row) },
            _ => ScoreTable::empty(),
        }
    }
}

pub fn file_name(table_number: u8) -> String {
    format!("COMERS{table_number:02}.REC")
}

pub fn txt_name(table_number: u8) -> String {
    format!("COMERS{table_number:02}.TXT")
}

pub fn is_score_char(c: char) -> bool {
    is_name_char(c) || REC_CHARS.contains(c)
}

pub fn find_any_case(dir: &Path, name: &str) -> std::io::Result<Option<String>> {
    match std::fs::symlink_metadata(dir.join(name)) {
        Ok(_) => return Ok(Some(name.to_owned())),
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
        Err(_) => {}
    }
    let entries = match std::fs::read_dir(dir) {
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied) => return Ok(None),
        entries => entries?,
    };
    let names = entries.map(|e| e.map(|e| e.file_name())).collect::<std::io::Result<Vec<_>>>()?;
    Ok(first_any_case(names.iter().map(|n| n.as_os_str()), name).map(String::from))
}

fn first_any_case<'a>(names: impl IntoIterator<Item = &'a OsStr>, name: &str) -> Option<&'a str> {
    let matches = names.into_iter().filter_map(|n| n.to_str()).filter(|n| n.eq_ignore_ascii_case(name));
    matches.min_by_key(|n| (*n != name, n.as_bytes()))
}

impl HighScoreRepository for HighScoreFiles {
    fn load(&self, table_number: u8) -> Result<ScoreTable, ScoreProblem> {
        let mut table = self.load_stored(table_number)?;
        mark_shipped(table_number, &mut table);
        Ok(table)
    }

    fn save(&self, table_number: u8, table: &ScoreTable) -> Result<(), SaveProblem> {
        let text = txt_text(table)?;
        make_folder(&self.base, &self.below)?;
        let found = find_any_case(&self.dir, &txt_name(table_number)).map_err(|_| SaveProblem::Unwritable)?;
        let target = self.dir.join(found.unwrap_or_else(|| txt_name(table_number)));
        let refused = match std::fs::symlink_metadata(&target) {
            Err(e) if e.kind() == ErrorKind::NotFound => false,
            Err(_) => return Err(SaveProblem::Unwritable),
            Ok(m) => m.file_type().is_symlink() || self.load(table_number).is_err(),
        };
        if refused {
            set_aside(&target)?;
        }
        let temp = self.dir.join(format!(".{}.tmp", txt_name(table_number)));
        clear_temp(&temp)?;
        let written = create_temp(&temp)
            .and_then(|mut f| {
                f.write_all(text.as_bytes())?;
                f.sync_all()
            })
            .and_then(|()| std::fs::rename(&temp, &target));
        if written.is_err() {
            let _ = std::fs::remove_file(&temp);
            return Err(SaveProblem::Unwritable);
        }
        Ok(())
    }
}

pub fn split(dir: PathBuf) -> (PathBuf, PathBuf) {
    let dir: PathBuf = dir.components().collect();
    match (dir.parent(), dir.file_name()) {
        (Some(parent), Some(name)) if parent.as_os_str().is_empty() => (PathBuf::from("."), PathBuf::from(name)),
        (Some(parent), Some(name)) => (parent.to_path_buf(), PathBuf::from(name)),
        _ => (dir, PathBuf::new()),
    }
}

fn make_folder(base: &Path, below: &Path) -> Result<(), SaveProblem> {
    if !std::fs::metadata(base).is_ok_and(|m| m.is_dir()) {
        return Err(SaveProblem::Unwritable);
    }
    let mut dir = base.to_path_buf();
    for level in below.components() {
        let Component::Normal(name) = level else { return Err(SaveProblem::Unwritable) };
        dir.push(name);
        match std::fs::create_dir(&dir) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(SaveProblem::Unwritable),
            _ => {}
        }
        if !std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
            return Err(SaveProblem::Unwritable);
        }
    }
    Ok(())
}

fn open_regular(path: &Path) -> Result<Option<File>, ScoreProblem> {
    #[cfg(unix)]
    let flags = libc::O_NONBLOCK;
    #[cfg(windows)]
    let flags = FILE_FLAG_BACKUP_SEMANTICS;
    let file = match OpenOptions::new().read(true).custom_flags(flags).open(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(ScoreProblem::Unreadable),
        Ok(f) => f,
    };
    if !file.metadata().map_err(|_| ScoreProblem::Unreadable)?.is_file() {
        return Err(ScoreProblem::NotAFile);
    }
    Ok(Some(file))
}

fn clear_temp(temp: &Path) -> Result<(), SaveProblem> {
    match std::fs::remove_file(temp) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(_) => set_aside(temp),
        Ok(()) => Ok(()),
    }
}

fn create_temp(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o644);
    #[cfg(windows)]
    options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    options.open(path)
}

#[cfg(windows)]
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

fn set_aside(target: &Path) -> Result<(), SaveProblem> {
    for k in 0..=BAD_MAX {
        let mut name = target.as_os_str().to_owned();
        name.push(if k == 0 { String::from(".bad") } else { format!(".bad.{k}") });
        let bad = PathBuf::from(name);
        match std::fs::symlink_metadata(&bad) {
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return std::fs::rename(target, &bad).map_err(|_| SaveProblem::Unwritable);
            }
            Err(_) => return Err(SaveProblem::Unwritable),
            Ok(_) => {}
        }
    }
    Err(SaveProblem::Unwritable)
}

fn mark_shipped(table_number: u8, table: &mut ScoreTable) {
    let (Some(bytes), Some(players)) = (SHIPPED_FILES.get(usize::from(table_number)), SHIPPED_PLAYERS.get(usize::from(table_number))) else {
        return;
    };
    let shipped = rec::parse(bytes).expect("the compiled-in shipped table parses");
    let shipped: Vec<ScoreRow> = shipped.into_iter().map(score_row).collect();
    for row in &mut table.rows {
        row.shipped = shipped.iter().zip(*players).find(|(s, _)| **s == *row).map(|(_, &p)| p);
    }
}

fn read_rec(file: File) -> Result<ScoreTable, ScoreProblem> {
    let mut bytes = Vec::with_capacity(rec::FILE_SIZE + 1);
    file.take(rec::FILE_SIZE as u64 + 1).read_to_end(&mut bytes).map_err(|_| ScoreProblem::Unreadable)?;
    let rows = rec::parse(&bytes).map_err(problem)?;
    Ok(ScoreTable { rows: rows.map(score_row) })
}

fn read_txt(file: File) -> Result<ScoreTable, ScoreProblem> {
    let mut bytes = Vec::new();
    file.take(TXT_MAX + 1).read_to_end(&mut bytes).map_err(|_| ScoreProblem::Unreadable)?;
    if bytes.len() as u64 > TXT_MAX {
        return Err(ScoreProblem::BadFormat { line: 0 });
    }
    let text = std::str::from_utf8(&bytes).map_err(|e| {
        let line = 1 + bytes[..e.valid_up_to()].iter().filter(|&&b| b == b'\n').count();
        ScoreProblem::BadFormat { line }
    })?;
    let mut lines = text.split('\n');
    if lines.next() != Some(SIGNATURE) {
        return Err(ScoreProblem::BadFormat { line: 1 });
    }
    let mut rows = Vec::with_capacity(TABLE_ROWS);
    for k in 0..TABLE_ROWS {
        let line = k + 2;
        let row = lines.next().and_then(txt_row).ok_or(ScoreProblem::BadFormat { line })?;
        rows.push(row);
    }
    if (lines.next(), lines.next()) != (Some(""), None) {
        return Err(ScoreProblem::BadFormat { line: TABLE_ROWS + 2 });
    }
    Ok(ScoreTable { rows: rows.try_into().expect("15 rows") })
}

fn txt_row(line: &str) -> Option<ScoreRow> {
    let f: Vec<&str> = line.split('\t').collect();
    let [name, grobl, land, oil, time, score, date] = f[..] else {
        return None;
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'-');
    Some(ScoreRow {
        name: score_text(name, NAME_MAX)?,
        grobl: real(grobl)?,
        land: real(land)?,
        oil: real(oil)?,
        time: if digits(time) { time.parse().ok()? } else { return None },
        score: if digits(score) { score.parse().ok()? } else { return None },
        date: score_text(date, DATE_MAX)?,
        shipped: None,
    })
}

fn score_text(s: &str, max: usize) -> Option<String> {
    (s.chars().count() <= max && s.chars().all(is_score_char)).then(|| s.to_string())
}

fn real(s: &str) -> Option<Real48> {
    if s.len() != 12 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut b = [0u8; 6];
    for (i, x) in b.iter_mut().enumerate() {
        *x = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(Real48::from_bytes(b))
}

pub fn check_score_text(table: &ScoreTable) -> Result<(), SaveProblem> {
    for (row, r) in table.rows.iter().enumerate() {
        if score_text(&r.name, NAME_MAX).is_none() {
            return Err(SaveProblem::BadText { row, field: "name" });
        }
        if score_text(&r.date, DATE_MAX).is_none() {
            return Err(SaveProblem::BadText { row, field: "date" });
        }
    }
    Ok(())
}

fn txt_text(table: &ScoreTable) -> Result<String, SaveProblem> {
    check_score_text(table)?;
    let mut out = format!("{SIGNATURE}\n");
    for r in &table.rows {
        let hex = |x: Real48| x.to_bytes().iter().map(|b| format!("{b:02x}")).collect::<String>();
        let _ = writeln!(out, "{}\t{}\t{}\t{}\t{}\t{}\t{}", r.name, hex(r.grobl), hex(r.land), hex(r.oil), r.time, r.score, r.date);
    }
    Ok(out)
}

fn problem(e: rec::RecError) -> ScoreProblem {
    match e {
        rec::RecError::BadSize(n) => ScoreProblem::BadSize(n),
        rec::RecError::BadStringLength { record, field, len } => ScoreProblem::BadText { row: record, field, len },
    }
}

fn score_row(r: rec::Row) -> ScoreRow {
    ScoreRow {
        name: r.name,
        grobl: Real48::from_bytes(r.grobl),
        land: Real48::from_bytes(r.land),
        oil: Real48::from_bytes(r.oil),
        time: r.time,
        score: r.score,
        date: r.date,
        shipped: None,
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn first_any_case_takes_the_exact_name_then_byte_order() {
        let pick = |names: &[&str], name| first_any_case(names.iter().map(OsStr::new), name).map(String::from);
        assert_eq!(pick(&["comers01.txt", "COMERS01.TXT", "Comers01.txt"], "COMERS01.TXT").as_deref(), Some("COMERS01.TXT"));
        assert_eq!(pick(&["comers01.rec", "Comers01.rec"], "COMERS01.REC").as_deref(), Some("Comers01.rec"), "C (43h) before c (63h)");
        assert_eq!(pick(&["comers01.txt"], "COMERS01.TXT").as_deref(), Some("comers01.txt"));
        let near = ["COMERS1.TXT", "COMERS01.TXT.bad", ".COMERS01.TXT.tmp", "COMERS01.TX", "COMERS01.REC", "СOMERS01.TXT"];
        assert_eq!(pick(&near, "COMERS01.TXT"), None, "the last starts with a Cyrillic С");
        #[cfg(unix)]
        let bad = <OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"COMERS01.TX\xff").to_owned();
        #[cfg(windows)]
        let bad = <std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&[0x43, 0x4F, 0x4D, 0xD800]);
        let not_utf8 = [bad.as_os_str(), OsStr::new("comers01.txt")];
        assert_eq!(first_any_case(not_utf8, "COMERS01.TXT"), Some("comers01.txt"));
    }

    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    #[cfg(windows)]
    use std::os::windows::fs::symlink_file as symlink;

    fn table_with(row: usize, name: &str, date: &str) -> ScoreTable {
        let mut t = ScoreTable::empty();
        t.rows[row].name = name.into();
        t.rows[row].date = date.into();
        t
    }

    #[test]
    fn the_text_check_refuses_a_bad_name() {
        for name in ["a\tb", "abcdefghijk"] {
            assert_eq!(check_score_text(&table_with(2, name, "1-01-01")), Err(SaveProblem::BadText { row: 2, field: "name" }), "{name:?}");
        }
        assert_eq!(check_score_text(&table_with(2, "abcdefghij", "1-01-01")), Ok(()));
    }

    #[test]
    fn the_text_check_refuses_a_bad_date() {
        for date in ["1-01-27\u{202e}", "123456789"] {
            assert_eq!(check_score_text(&table_with(6, "a", date)), Err(SaveProblem::BadText { row: 6, field: "date" }), "{date:?}");
        }
        assert_eq!(check_score_text(&table_with(6, "a", "12345678")), Ok(()));
    }

    #[test]
    fn the_temp_create_fails_on_a_symlink_and_never_writes_through() {
        let d = std::env::temp_dir().join(format!("adapter-highscores-create-temp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("victim"), "keep me").unwrap();
        symlink(d.join("victim"), d.join(".COMERS01.TXT.tmp")).unwrap();
        let got = create_temp(&d.join(".COMERS01.TXT.tmp")).map(|mut f| f.write_all(b"table"));
        assert_eq!(got.err().map(|e| e.kind()), Some(ErrorKind::AlreadyExists));
        assert_eq!(std::fs::read_to_string(d.join("victim")).unwrap(), "keep me");
        symlink(d.join("gone"), d.join(".COMERS02.TXT.tmp")).unwrap();
        let got = create_temp(&d.join(".COMERS02.TXT.tmp")).map(|mut f| f.write_all(b"table"));
        assert_eq!(got.err().map(|e| e.kind()), Some(ErrorKind::AlreadyExists));
        assert!(!d.join("gone").exists(), "the dangling link's target was made");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
