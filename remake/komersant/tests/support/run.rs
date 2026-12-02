//! A recorded run under `spec/stand/runs/<name>/`: `run.in` through the stand's own parser, and `expect.tsv`
//! (docs/test-strategy.md § 2.3-2.4). A row that the recording does not back is rejected.
use app::ports::Key;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Run {
    pub dir: PathBuf,
    pub script: stand::Script,
    /// The seed as the LongInt at `DS:1D08`: the `run.in` bytes in memory order.
    pub seed: u32,
    pub keys: Vec<Key>,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub dump: u32,
    /// Keys consumed when the dump was taken, counted from the first key of `run.in`.
    pub keys: usize,
    pub field: String,
    /// `<empty>` in the file is the empty string here.
    pub value: String,
    pub source: Source,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Screen { file: String, line: usize },
    /// A `memdump` taken with the dump; the value is its bytes in hex.
    Memory { addr: String },
}

pub fn run_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/stand/runs").join(name)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

impl Run {
    pub fn load(name: &str) -> Result<Run, String> {
        let dir = run_dir(name);
        let (run_in, expect) = (read(&dir.join("run.in"))?, read(&dir.join("expect.tsv"))?);
        Run::parse(dir, &run_in, &expect)
    }

    pub fn parse(dir: PathBuf, run_in: &str, expect: &str) -> Result<Run, String> {
        let script = stand::parse(run_in).map_err(|e| format!("run.in: {e}"))?;
        let seed = u32::from_le_bytes(script.seed.ok_or("run.in: a golden replay needs a seed, not `seed none`")?);
        let keys = script.keys.iter().map(|k| key(k)).collect::<Result<_, _>>()?;
        let mut run = Run { dir, script, seed, keys, rows: vec![] };
        run.rows = run.parse_expect(expect)?;
        Ok(run)
    }

    pub fn parse_expect(&self, text: &str) -> Result<Vec<Row>, String> {
        let rows = text.lines().enumerate().filter(|(_, l)| !l.starts_with('#'));
        rows.map(|(n, l)| self.row(l).map_err(|e| format!("expect.tsv line {}: {e}", n + 1))).collect()
    }

    fn row(&self, line: &str) -> Result<Row, String> {
        let [dump, keys, field, value, source] = line.split('\t').collect::<Vec<_>>()[..] else {
            return Err(format!("5 tab-separated fields expected: {line:?}"));
        };
        let dump: u32 = dump.parse().map_err(|_| format!("dump {dump:?} is not a number"))?;
        let keys: usize = keys.parse().map_err(|_| format!("keys {keys:?} is not a number"))?;
        let s = &self.script;
        if dump >= s.dump_count {
            let taken = if s.feed { format!("a feed run of {} keys takes {} dumps", self.keys.len(), s.dump_count) } else { format!("`dump ... count {}`", s.dump_count) };
            return Err(format!("dump {dump} was not taken ({taken})"));
        }
        if keys != self.keys_before(dump) {
            return Err(format!("dump {dump} follows {} keys (§ 2.3), the row says {keys}", self.keys_before(dump)));
        }
        if field.is_empty() {
            return Err("empty field".into());
        }
        let value = match value {
            "" => return Err("empty value (write `<empty>`)".into()),
            "<empty>" => String::new(),
            v => v.to_string(),
        };
        let source = match source.strip_prefix("mem ") {
            Some(addr) => self.check_memory(dump, addr, &value)?,
            None => self.check_screen(dump, source, &value)?,
        };
        Ok(Row { dump, keys, field: field.to_string(), value, source })
    }

    /// Key k is typed at `wait + (k-1)·pace`, so the dump at time T follows `floor((T - wait)/pace) + 1` keys, at most all
    /// of them; in a `feed` run dump k is taken at the read of key k + 1, so it follows k keys (docs/test-strategy.md § 2.3).
    fn keys_before(&self, dump: u32) -> usize {
        let s = &self.script;
        if s.feed {
            return dump as usize;
        }
        let t = s.dump_start + f64::from(dump) * s.dump_every;
        let typed = if t < s.wait { 0 } else { ((t - s.wait) / s.pace).floor() as usize + 1 };
        typed.min(self.keys.len())
    }

    /// The screen is the row's own dump (`screens/NN.txt`, or the `final` file for the last dump), and the value is a
    /// whole field of the cited line.
    fn check_screen(&self, dump: u32, source: &str, value: &str) -> Result<Source, String> {
        let bad = || format!("source {source:?}: `FILE:LINE` or `mem SEG:OFF` expected");
        let (file, line) = source.rsplit_once(':').ok_or_else(bad)?;
        let line: usize = line.parse().ok().filter(|&n| n > 0).ok_or_else(bad)?;
        let last = dump + 1 == self.script.dump_count;
        if file != format!("screens/{dump:02}.txt") && !(last && self.script.final_screen.as_deref() == Some(file)) {
            return Err(format!("{file} is not dump {dump}'s screen"));
        }
        let text = read(&self.dir.join(file))?;
        let at = text.lines().nth(line - 1).ok_or_else(|| format!("{file} has no line {line}"))?;
        match value {
            "" if !has_empty_field(at) => Err(format!("no empty field on {file}:{line}: {at:?}")),
            "" => Ok(()),
            v if !has_whole_field(at, v) => Err(format!("{v:?} is not a whole field on {file}:{line}: {at:?}")),
            _ => Ok(()),
        }?;
        Ok(Source::Screen { file: file.to_string(), line })
    }

    fn check_memory(&self, dump: u32, addr: &str, value: &str) -> Result<Source, String> {
        let m = self.script.memdumps.iter().find(|m| {
            format!("{}:{:04X}", m.seg.map_or("DS".into(), |s| format!("{s:04X}")), m.off) == addr
        });
        let m = m.ok_or_else(|| format!("mem {addr}: no `memdump` of that address in run.in"))?;
        let path = self.dir.join(format!("dumps/{dump:02}.{}", m.name));
        let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        if hex != value {
            return Err(format!("mem {addr}: {} holds {hex}, the row says {value}", path.display()));
        }
        Ok(Source::Memory { addr: addr.to_string() })
    }
}

/// The value stands alone on the line: after the line's start, a blank or a label's colon, and before a blank or the end.
fn has_whole_field(line: &str, value: &str) -> bool {
    line.match_indices(value).any(|(i, _)| {
        let before = line[..i].chars().next_back();
        let after = line[i + value.len()..].chars().next();
        matches!(before, None | Some(' ' | ':')) && matches!(after, None | Some(' '))
    })
}

/// A label's colon followed only by blanks up to the box border or the line's end, as the name prompt before a letter.
fn has_empty_field(line: &str) -> bool {
    line.match_indices(':').any(|(i, _)| {
        let rest = line[i + 1..].trim_start_matches(' ');
        rest.is_empty() || rest.starts_with(['│', '║'])
    })
}

/// A stand key name as the `Key` the original reads; the stand's other names have no `Key`. An arrow is its BIOS scan code + 80h,
/// as the market reads it (0000:2BAC-2BE7, app/src/market.rs `UP`..`RIGHT`).
pub fn key(name: &str) -> Result<Key, String> {
    let f = name.strip_prefix('f').and_then(|n| n.parse::<u8>().ok());
    match (name, f) {
        ("up", _) => Ok(Key::Other(0x48 + 0x80)),
        ("down", _) => Ok(Key::Other(0x50 + 0x80)),
        ("left", _) => Ok(Key::Other(0x4B + 0x80)),
        ("right", _) => Ok(Key::Other(0x4D + 0x80)),
        ("enter", _) => Ok(Key::Enter),
        ("esc", _) => Ok(Key::Esc),
        ("bs", _) => Ok(Key::Backspace),
        ("space", _) => Ok(Key::Char(' ')),
        ("home", _) => Ok(Key::Home),
        (_, Some(n @ 1..=10)) => Ok(Key::F(n)),
        _ if name.len() == 1 && name.bytes().all(|b| b.is_ascii_alphanumeric()) => {
            Ok(Key::Char(char::from(name.as_bytes()[0])))
        }
        _ => Err(format!("key `{name}` is not one the original reads")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUMPS: &str = "#dump\tkeys\tfield\tvalue\tsource\n";

    #[test]
    fn a_feed_run_has_dump_k_after_k_keys_and_a_typed_run_keeps_its_timing() {
        let feed = Run::parse(run_dir("none"), "seed 78563412\nclock vclock\nfeed\nkeys enter home space\n", DUMPS).unwrap();
        assert_eq!((0..4).map(|d| feed.keys_before(d)).collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(feed.keys[1], Key::Home);
        assert_eq!((key("A"), key("a")), (Ok(Key::Char('A')), Ok(Key::Char('a'))), "the credits read 41h, `A`, only");
        // the aligned bank recording (§ 2.3): dump i follows i + 3 keys
        let typed = Run::load("bank-seed-78563412-aligned").unwrap();
        assert_eq!((typed.keys_before(0), typed.keys_before(5)), (3, 8));
    }
}

