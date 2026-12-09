#[allow(dead_code)]
mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use support::run::{run_dir, Run};

fn recording_faults(dir: &Path) -> Vec<String> {
    let mut faults = vec![];
    let run_in = match fs::read_to_string(dir.join("run.in")) {
        Ok(t) => t,
        Err(e) => return vec![format!("run.in: {e}")],
    };
    let script = match stand::parse(&run_in) {
        Ok(s) => s,
        Err(e) => return vec![format!("run.in: {e}")],
    };
    let cited: Option<BTreeSet<u32>> = match fs::read_to_string(dir.join("expect.tsv")) {
        Ok(expect) => match Run::parse(dir.to_path_buf(), &run_in, &expect) {
            Ok(run) => Some(run.rows.iter().map(|r| r.dump).collect()),
            Err(e) => {
                faults.push(e);
                None
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(BTreeSet::new()),
        Err(e) => {
            faults.push(format!("expect.tsv: {e}"));
            None
        }
    };
    let kept = check_dumps(dir, &script, &mut faults);
    check_screens(dir, &kept, &mut faults);
    let last = script.dump_count - 1;
    if !kept.contains(&last) {
        faults.push(format!("dumps/{last:02}.bin: the last dump is not kept"));
    }
    let every: BTreeSet<u32> = (0..script.dump_count).collect();
    if kept != every {
        let cut = cited.map(|mut c| {
            c.insert(last);
            c
        });
        if !script.feed {
            let missing: Vec<u32> = every.difference(&kept).copied().collect();
            faults.push(format!("dumps/: a typed run keeps every dump, and {missing:?} are missing"));
        } else if cut.is_some_and(|cut| cut != kept) {
            faults.push("dumps/: a feed run keeps every dump, or exactly the cited ones and the last".into());
        }
    }
    if let Some(name) = &script.final_screen {
        let screen = format!("screens/{last:02}.txt");
        match (fs::read(dir.join(name)), fs::read(dir.join(&screen))) {
            (Ok(f), Ok(s)) if f != s => faults.push(format!("{name}: not {screen} byte for byte")),
            (Err(e), _) => faults.push(format!("{name}: {e}")),
            _ => {}
        }
    }
    faults
}

fn check_dumps(dir: &Path, script: &stand::Script, faults: &mut Vec<String>) -> BTreeSet<u32> {
    let files = list(&dir.join("dumps"), faults);
    let kept: BTreeSet<u32> = files.iter().filter_map(|f| f.strip_suffix(".bin")).filter_map(dump_number).collect();
    for file in &files {
        let at = format!("dumps/{file}");
        let Some((n, ext)) = file.split_once('.').and_then(|(stem, ext)| Some((dump_number(stem)?, ext))) else {
            faults.push(format!("{at}: not NN.EXT"));
            continue;
        };
        if n >= script.dump_count {
            faults.push(format!("{at}: run.in takes {} dumps", script.dump_count));
        }
        if !kept.contains(&n) {
            faults.push(format!("{at}: dumps/{n:02}.bin is not kept"));
        }
        let Ok(bytes) = fs::read(dir.join("dumps").join(file)) else {
            faults.push(format!("{at}: unreadable"));
            continue;
        };
        let size = match ext {
            "bin" => {
                check_screen(dir, n, &bytes, faults);
                screen::SCREEN_BYTES
            }
            "keys" if script.feed => {
                if bytes.len() == 2 && u16::from_le_bytes([bytes[0], bytes[1]]) != n as u16 {
                    faults.push(format!("{at}: VCLOCK's key count is not {n}"));
                }
                2
            }
            _ => match script.memdumps.iter().find(|m| m.name == ext) {
                Some(m) => m.len,
                None => {
                    faults.push(format!("{at}: not a dump, a feed key count or a memdump of run.in"));
                    continue;
                }
            },
        };
        if bytes.len() != size {
            faults.push(format!("{at}: {} bytes, {size} expected", bytes.len()));
        }
    }
    for n in &kept {
        let wanted = script.memdumps.iter().map(|m| m.name.as_str()).chain(script.feed.then_some("keys"));
        for ext in wanted.filter(|ext| !files.contains(&format!("{n:02}.{ext}"))) {
            faults.push(format!("dumps/{n:02}.{ext}: missing, dump {n} is kept"));
        }
    }
    kept
}

fn check_screen(dir: &Path, n: u32, dump: &[u8], faults: &mut Vec<String>) {
    let Ok(decoded) = screen::decode(dump) else { return };
    for (file, want) in [(format!("screens/{n:02}.txt"), decoded.text_block()), (format!("screens/{n:02}.attrs"), decoded.attr_block())] {
        match fs::read_to_string(dir.join(&file)) {
            Ok(have) if have != want => faults.push(format!("dumps/{n:02}.bin: does not decode to {file}")),
            Err(e) => faults.push(format!("{file}: {e}")),
            _ => {}
        }
    }
}

fn check_screens(dir: &Path, kept: &BTreeSet<u32>, faults: &mut Vec<String>) {
    for file in list(&dir.join("screens"), faults) {
        let n = file.strip_suffix(".txt").or_else(|| file.strip_suffix(".attrs")).and_then(dump_number);
        if !n.is_some_and(|n| kept.contains(&n)) {
            faults.push(format!("screens/{file}: not the screen of a kept dump"));
        }
    }
}

fn dump_number(stem: &str) -> Option<u32> {
    stem.parse().ok().filter(|n: &u32| format!("{n:02}") == stem)
}

fn list(dir: &Path, faults: &mut Vec<String>) -> Vec<String> {
    match fs::read_dir(dir) {
        Ok(entries) => entries.map(|e| e.unwrap().file_name().into_string().unwrap()).collect(),
        Err(e) => {
            faults.push(format!("{}: {e}", dir.display()));
            vec![]
        }
    }
}

fn tree_faults(root: &Path) -> Vec<String> {
    let mut dirs: Vec<_> = fs::read_dir(root).unwrap_or_else(|e| panic!("{}: {e}", root.display())).map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    assert!(!dirs.is_empty(), "no recording under {}", root.display());
    let name = |d: &PathBuf| d.file_name().unwrap().to_string_lossy().into_owned();
    dirs.iter().flat_map(|d| recording_faults(d).into_iter().map(move |f| format!("{}/{f}", name(d)))).collect()
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn every_recording_holds_together() {
    let faults = tree_faults(&run_dir(""));
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

struct Scratch(PathBuf);

impl Scratch {
    fn of(name: &str, tag: &str) -> Scratch {
        let to = std::env::temp_dir().join(format!("komersant-recordings-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&to);
        copy_tree(&run_dir(name), &to);
        Scratch(to)
    }

    fn edit(&self, file: &str, change: impl FnOnce(&mut Vec<u8>)) {
        let path = self.0.join(file);
        let mut bytes = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let before = bytes.clone();
        change(&mut bytes);
        assert_ne!(bytes, before, "the plant in {file} changed nothing");
        fs::write(path, bytes).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display())) {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &to.join(e.file_name()));
        } else {
            fs::copy(e.path(), to.join(e.file_name())).unwrap();
        }
    }
}

const FEED: &str = "events-decree-6a573412";
const TYPED: &str = "checklist-s05";

fn assert_one_fault(copy: &Scratch, expected: &str) {
    let faults = recording_faults(&copy.0);
    assert!(faults.len() == 1 && faults[0].contains(expected), "expected one fault with {expected:?}, got {faults:#?}");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn an_untouched_copy_has_no_fault() {
    for name in [FEED, TYPED] {
        let copy = Scratch::of(name, "clean");
        assert_eq!(recording_faults(&copy.0), Vec::<String>::new(), "{name}");
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_row_the_recording_does_not_back_is_a_fault() {
    let copy = Scratch::of(FEED, "expect");
    copy.edit("expect.tsv", |b| *b = String::from_utf8(b.clone()).unwrap().replacen("\t1-Jan-2000\t", "\tNOTADATE\t", 1).into_bytes());
    assert_one_fault(&copy, "expect.tsv line 2: \"NOTADATE\" is not a whole field");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_dump_whose_character_differs_from_its_screen_text_is_a_fault() {
    let copy = Scratch::of(FEED, "text");
    copy.edit("dumps/10.bin", |b| b[2] ^= 0x01);
    assert_one_fault(&copy, "dumps/10.bin: does not decode to screens/10.txt");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_dump_whose_attribute_differs_from_its_attrs_file_is_a_fault() {
    let copy = Scratch::of(FEED, "attrs");
    copy.edit("dumps/10.bin", |b| b[3] ^= 0x01);
    assert_one_fault(&copy, "dumps/10.bin: does not decode to screens/10.attrs");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_memdump_of_another_size_than_run_in_declares_is_a_fault() {
    let copy = Scratch::of("events-week-2c573412", "memdump");
    copy.edit("dumps/00.cash", |b| *b = b"cash 50000\n".to_vec());
    assert_one_fault(&copy, "dumps/00.cash: 11 bytes, 6 expected");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_final_file_that_is_not_the_last_screen_is_a_fault() {
    let copy = Scratch::of(FEED, "final");
    copy.edit("final.txt", |b| {
        let at = b.iter().position(u8::is_ascii_digit).unwrap();
        b[at] = if b[at] == b'0' { b'1' } else { b'0' };
    });
    assert_one_fault(&copy, "final.txt: not screens/17.txt byte for byte");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_file_run_in_does_not_declare_is_a_fault() {
    let copy = Scratch::of(FEED, "undeclared");
    fs::write(copy.0.join("dumps/10.extra"), b"x").unwrap();
    assert_one_fault(&copy, "dumps/10.extra: not a dump, a feed key count or a memdump of run.in");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_typed_run_missing_a_dump_is_a_fault() {
    let copy = Scratch::of(TYPED, "gap");
    for file in ["dumps/00.bin", "screens/00.txt", "screens/00.attrs"] {
        fs::remove_file(copy.0.join(file)).unwrap();
    }
    assert_one_fault(&copy, "a typed run keeps every dump, and [0] are missing");
}

fn assert_has_fault(copy: &Scratch, expected: &str) {
    let faults = recording_faults(&copy.0);
    assert!(faults.iter().any(|f| f.contains(expected)), "expected a fault with {expected:?}, got {faults:#?}");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_feed_key_count_other_than_the_dump_number_is_a_fault() {
    let copy = Scratch::of(FEED, "keys");
    copy.edit("dumps/10.keys", |b| *b = vec![5, 0]);
    assert_one_fault(&copy, "dumps/10.keys: VCLOCK's key count is not 10");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_kept_dump_without_one_of_its_memdumps_is_a_fault() {
    let copy = Scratch::of("events-week-2c573412", "missing");
    fs::remove_file(copy.0.join("dumps/00.cash")).unwrap();
    assert_one_fault(&copy, "dumps/00.cash: missing, dump 0 is kept");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_recording_without_its_last_dump_is_a_fault() {
    let copy = Scratch::of(FEED, "last");
    for ext in ["bin", "keys", "cash", "bc", "oil", "land", "hosp", "date"] {
        fs::remove_file(copy.0.join(format!("dumps/17.{ext}"))).unwrap();
    }
    for file in ["screens/17.txt", "screens/17.attrs"] {
        fs::remove_file(copy.0.join(file)).unwrap();
    }
    assert_has_fault(&copy, "dumps/17.bin: the last dump is not kept");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_screen_file_of_no_kept_dump_is_a_fault() {
    let copy = Scratch::of(FEED, "screens");
    fs::write(copy.0.join("screens/10.extra"), b"x").unwrap();
    assert_one_fault(&copy, "screens/10.extra: not the screen of a kept dump");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_dump_file_whose_dump_is_not_kept_is_a_fault() {
    let copy = Scratch::of(FEED, "orphan");
    fs::copy(copy.0.join("dumps/10.cash"), copy.0.join("dumps/16.cash")).unwrap();
    assert_one_fault(&copy, "dumps/16.cash: dumps/16.bin is not kept");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_dump_number_past_the_runs_dumps_is_a_fault() {
    let copy = Scratch::of(FEED, "past");
    fs::copy(copy.0.join("dumps/10.cash"), copy.0.join("dumps/18.cash")).unwrap();
    assert_has_fault(&copy, "dumps/18.cash: run.in takes 18 dumps");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn an_unreadable_expect_file_is_a_fault() {
    let copy = Scratch::of(FEED, "utf8");
    copy.edit("expect.tsv", |b| b.push(0xFF));
    assert_one_fault(&copy, "expect.tsv: stream did not contain valid UTF-8");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_cut_feed_run_that_keeps_an_uncited_dump_is_a_fault() {
    let copy = Scratch::of(FEED, "uncited");
    copy.edit("expect.tsv", |b| {
        let text = String::from_utf8(b.clone()).unwrap();
        *b = text.lines().filter(|l| !l.starts_with("11\t")).map(|l| format!("{l}\n")).collect::<String>().into_bytes();
    });
    assert_one_fault(&copy, "dumps/: a feed run keeps every dump, or exactly the cited ones and the last");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_walk_names_a_fault_in_any_recording_and_skips_stray_files() {
    let root = Scratch(std::env::temp_dir().join(format!("komersant-recordings-{}-tree", std::process::id())));
    let _ = fs::remove_dir_all(&root.0);
    copy_tree(&run_dir(FEED), &root.0.join(FEED));
    fs::write(root.0.join(".DS_Store"), b"").unwrap();
    assert_eq!(tree_faults(&root.0), Vec::<String>::new());
    let dump = root.0.join(FEED).join("dumps/10.bin");
    let mut bytes = fs::read(&dump).unwrap_or_else(|e| panic!("{}: {e}", dump.display()));
    bytes[2] ^= 0x01;
    fs::write(dump, bytes).unwrap();
    assert_eq!(tree_faults(&root.0), [format!("{FEED}/dumps/10.bin: does not decode to screens/10.txt")]);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_missing_or_invalid_run_in_is_a_fault() {
    let copy = Scratch::of(FEED, "runin");
    copy.edit("run.in", |b| b.extend_from_slice(b"bogus\n"));
    assert_one_fault(&copy, "run.in: ");
    fs::remove_file(copy.0.join("run.in")).unwrap();
    assert_one_fault(&copy, "run.in: No such file");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_dump_file_not_named_as_the_stand_names_it_is_a_fault() {
    let copy = Scratch::of(FEED, "name");
    fs::copy(copy.0.join("dumps/10.cash"), copy.0.join("dumps/7.cash")).unwrap();
    assert_one_fault(&copy, "dumps/7.cash: not NN.EXT");
}

#[cfg(unix)]
#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn an_unreadable_dump_file_is_a_fault() {
    use std::os::unix::fs::PermissionsExt;
    let copy = Scratch::of(FEED, "unreadable");
    fs::set_permissions(copy.0.join("dumps/10.oil"), fs::Permissions::from_mode(0o000)).unwrap();
    assert_has_fault(&copy, "dumps/10.oil: unreadable");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_dump_without_its_screen_file_is_a_fault() {
    let copy = Scratch::of(FEED, "noattrs");
    fs::remove_file(copy.0.join("screens/10.attrs")).unwrap();
    assert_one_fault(&copy, "screens/10.attrs: No such file");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_missing_final_file_is_a_fault() {
    let copy = Scratch::of(FEED, "nofinal");
    fs::remove_file(copy.0.join("final.txt")).unwrap();
    assert_one_fault(&copy, "final.txt: No such file");
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_recording_without_its_dumps_folder_is_a_fault() {
    let copy = Scratch::of(FEED, "nodumps");
    fs::remove_dir_all(copy.0.join("dumps")).unwrap();
    assert_has_fault(&copy, "/dumps: No such file");
}
