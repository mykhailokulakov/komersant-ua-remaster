//! `HighScoreRepository` over the original's `COMERSnn.REC` files (read only) and the remake's own UTF-8 `COMERSnn.TXT`
//! (`spec/high-scores.md` rules 10, 11, 16 to 16.2; `spec/formats.md` § .TXT; R15, R29).
use app::ports::{HighScoreRepository, SaveProblem, ScoreProblem};
use domain::high_scores::{is_name_char, ScoreRow, ScoreTable, DATE_MAX, NAME_MAX, TABLE_ROWS};
use domain::real48::Real48;
use std::fmt::Write as _;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// The `.TXT` file's first line.
const SIGNATURE: &str = "KOMERSANT SCORES 1";
/// Far above the largest file the writer makes (about 2 KB: 15 rows of at most 18 characters of 4 bytes, 3 × 12 hex digits,
/// 11 + 5 digits and 6 tabs).
const TXT_MAX: u64 = 4096;
/// Every character `rec` can give: the 256 CP866 bytes decoded by `encoding_rs`, then passed through `printable::glyphs`
/// (bytes 00-1F and 7F as their pictures; FF is U+00A0, the no-break space). `app`'s test fake keeps the same list.
const REC_CHARS: &str = "␀☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼ !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~⌂АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмноп░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀рстуфхцчшщъыьэюяЁёЄєЇїЎў°∙·√№¤■\u{a0}";
/// A refused `.TXT` is set aside under the first free one of `.bad`, `.bad.1` … up to this number.
const BAD_MAX: u32 = 999;

/// The table files in one directory.
pub struct HighScoreFiles {
    dir: PathBuf,
}

impl HighScoreFiles {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }
}

/// `'Comers' + ZeroPad2(n) + '.rec'` (rule 10, 0DB6:1798-17BC) as DOS stores the 8.3 name, upper case: `COMERSnn.REC`, `Str(n)`
/// with a leading `0` when it is one digit. Only this exact spelling is opened.
pub fn file_name(table_number: u8) -> String {
    format!("COMERS{table_number:02}.REC")
}

/// The remake's own file for table `n`, beside the original's (R29, `spec/formats.md` § .TXT).
pub fn txt_name(table_number: u8) -> String {
    format!("COMERS{table_number:02}.TXT")
}

/// A character a name or a date of the `.TXT` file may hold: a name character (R29) or one a `.REC` can give, so an old
/// row is kept as it is (KOM-149 Q1). No tab, line end, control, bidi or wide character is one.
pub fn is_score_char(c: char) -> bool {
    is_name_char(c) || REC_CHARS.contains(c)
}

impl HighScoreRepository for HighScoreFiles {
    /// The `.TXT` when there is one, else the `.REC`, else the empty table (rules 11, 16.1). A refused `.TXT` is refused,
    /// with no fall-back to the `.REC`.
    fn load(&self, table_number: u8) -> Result<ScoreTable, ScoreProblem> {
        match open_regular(&self.dir.join(txt_name(table_number)))? {
            Some(file) => read_txt(file),
            None => match open_regular(&self.dir.join(file_name(table_number)))? {
                Some(file) => read_rec(file),
                None => Ok(ScoreTable::empty()),
            },
        }
    }

    /// Rule 16.2: the text is checked, a refused file at the name is set aside, then whatever is at the temp name is removed
    /// and the table goes to a new temp file that is synced and renamed over the name. A failure leaves the file that was there
    /// whole.
    fn save(&self, table_number: u8, table: &ScoreTable) -> Result<(), SaveProblem> {
        let text = txt_text(table)?;
        let target = self.dir.join(txt_name(table_number));
        let refused = match std::fs::symlink_metadata(&target) {
            Err(e) if e.kind() == ErrorKind::NotFound => false,
            Err(_) => return Err(SaveProblem::Unwritable),
            // a symlink is never written through, whatever it points to (Hunt 23 area 5)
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
        // shortcut: the directory is not fsynced after the rename, so a power cut may lose the year's file; fsync it if that matters
        Ok(())
    }
}

/// The file at `path` opened for reading, `None` when it is missing. O_NONBLOCK: opening a FIFO with no writer returns at once
/// instead of waiting; the type is then read from the open handle.
fn open_regular(path: &Path) -> Result<Option<File>, ScoreProblem> {
    let file = match OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(ScoreProblem::Unreadable),
        Ok(f) => f,
    };
    if !file.metadata().map_err(|_| ScoreProblem::Unreadable)?.is_file() {
        return Err(ScoreProblem::NotAFile);
    }
    Ok(Some(file))
}

/// Removes what a run ended by a signal mid-write left at the temp name (Hunt 26 F1). `unlink` removes a symlink itself, not
/// its target; an entry it cannot remove, such as a directory, is set aside (KOM-205 QUAL 7).
fn clear_temp(temp: &Path) -> Result<(), SaveProblem> {
    match std::fs::remove_file(temp) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(_) => set_aside(temp),
        Ok(()) => Ok(()),
    }
}

/// A new file at `path`. O_EXCL fails on any entry there and never follows a symlink, so a link planted after `clear_temp`
/// is never written through.
fn create_temp(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().write(true).create_new(true).mode(0o644).open(path)
}

/// Moves a refused entry to the first free `.bad`, `.bad.1` …, never over an earlier one. `rename` moves a symlink itself.
fn set_aside(target: &Path) -> Result<(), SaveProblem> {
    for k in 0..=BAD_MAX {
        let mut name = target.as_os_str().to_owned();
        name.push(if k == 0 { String::from(".bad") } else { format!(".bad.{k}") });
        let bad = PathBuf::from(name);
        match std::fs::symlink_metadata(&bad) {
            Err(e) if e.kind() == ErrorKind::NotFound => {
                // shortcut: an entry made at `bad` between the check and the rename is replaced; only a process writing into
                // the game folder at that instant can do it
                return std::fs::rename(target, &bad).map_err(|_| SaveProblem::Unwritable);
            }
            Err(_) => return Err(SaveProblem::Unwritable),
            Ok(_) => {}
        }
    }
    Err(SaveProblem::Unwritable)
}

fn read_rec(file: File) -> Result<ScoreTable, ScoreProblem> {
    let mut bytes = Vec::with_capacity(rec::FILE_SIZE + 1);
    file.take(rec::FILE_SIZE as u64 + 1).read_to_end(&mut bytes).map_err(|_| ScoreProblem::Unreadable)?;
    let rows = rec::parse(&bytes).map_err(problem)?;
    Ok(ScoreTable { rows: rows.map(score_row) })
}

/// `spec/formats.md` § .TXT: the signature line, then 15 lines of 7 tab-separated fields, each line ending in LF.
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
    })
}

fn score_text(s: &str, max: usize) -> Option<String> {
    (s.chars().count() <= max && s.chars().all(is_score_char)).then(|| s.to_string())
}

/// 12 hex digits, the Real48's 6 bytes in file order.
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

/// The first name or date of `table` the reader would refuse, which no `save` keeps (rule 16.2, R28). A row's `time` and
/// `score` need no check: their numbers are written in the form `read_txt` reads back.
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

/// The `.TXT` text of `table`, or the first name or date the reader would refuse.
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn table_with(row: usize, name: &str, date: &str) -> ScoreTable {
        let mut t = ScoreTable::empty();
        t.rows[row].name = name.into();
        t.rows[row].date = date.into();
        t
    }

    /// QUAL 1 (PR-183): a name with a character outside `is_score_char`, or over `NAME_MAX` characters, is refused.
    #[test]
    fn the_text_check_refuses_a_bad_name() {
        for name in ["a\tb", "abcdefghijk"] {
            assert_eq!(check_score_text(&table_with(2, name, "1-01-01")), Err(SaveProblem::BadText { row: 2, field: "name" }), "{name:?}");
        }
        assert_eq!(check_score_text(&table_with(2, "abcdefghij", "1-01-01")), Ok(()));
    }

    /// QUAL 1 (PR-183): a date with a character outside `is_score_char`, or over `DATE_MAX` characters, is refused.
    #[test]
    fn the_text_check_refuses_a_bad_date() {
        for date in ["1-01-27\u{202e}", "123456789"] {
            assert_eq!(check_score_text(&table_with(6, "a", date)), Err(SaveProblem::BadText { row: 6, field: "date" }), "{date:?}");
        }
        assert_eq!(check_score_text(&table_with(6, "a", "12345678")), Ok(()));
    }

    /// KOM-205 QUAL 1 (PR-175 QUAL 1): the create never goes through a symlink at the temp name, so a link planted between
    /// `clear_temp` and the create leaves its target unchanged.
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
        std::fs::remove_dir_all(&d).unwrap();
    }
}
