use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[path = "support/public.rs"]
mod public;
use public::{is_public, strip_comments};

const LIST: &str = "tools/public-files.txt";
const RUSSIAN_ONLY: [char; 8] = ['ы', 'э', 'ъ', 'ё', 'Ы', 'Э', 'Ъ', 'Ё'];

const ALLOWED: [(&str, usize, &str); 7] = [
    ("remake/adapter-highscores/src/lib.rs", 8, "the CP866 table of every character a .REC name can hold"),
    ("remake/app/tests/support/mod.rs", 8, "the same CP866 table in app's fake"),
    ("tools/catalogue/src/lib.rs", 16, "the lint's alphabet, twice"),
    ("tools/catalogue/tests/extract.rs", 14, "the lint's alphabet, and invented text planting each letter"),
    ("tools/catalogue/tests/public.rs", 7, "invented text planting the letters, and the lint's message naming ы"),
    ("remake/komersant/tests/hint_line.rs", 1, "an invented plant for the fake's Russian-letter check"),
    ("remake/komersant/tests/russian_letters.rs", 21, "this check's own alphabet and the letters its tests plant"),
];

const UKRAINIAN_TOO: [&str; 2] = ["кредит", "момент"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn all_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name() != Some("target".as_ref()) {
                all_files(&p, out);
            }
        } else {
            out.push(p);
        }
    }
}

fn public_texts(root: &Path, list: &str) -> Vec<(String, String)> {
    let mut files = vec![];
    for d in ["remake", "tools"] {
        all_files(&root.join(d), &mut files);
    }
    let single = list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(['#', '!']) && !l.contains('*'));
    files.extend(single.map(|l| root.join(l)).filter(|p| p.is_file()));
    files.sort();
    let mut out = vec![];
    for f in files {
        let name = f.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
        if !is_public(list, &name) {
            continue;
        }
        let Ok(text) = String::from_utf8(std::fs::read(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display()))) else { continue };
        out.push((name.clone(), if name.ends_with(".rs") { strip_comments(&text) } else { text }));
    }
    out
}

fn letter_faults(root: &Path, list: &str, allowed: &[(&str, usize, &str)]) -> Vec<String> {
    let mut faults = vec![];
    let mut seen = BTreeSet::new();
    for (name, text) in public_texts(root, list) {
        let count = text.chars().filter(|c| RUSSIAN_ONLY.contains(c)).count();
        match allowed.iter().find(|a| a.0 == name) {
            Some(&(_, want, _)) => {
                seen.insert(name.clone());
                if count != want {
                    faults.push(format!("{name}: {count} letters Ukrainian lacks outside comments, the allow-list says {want}"));
                }
            }
            None => {
                for (n, line) in text.lines().enumerate().filter(|(_, l)| l.contains(RUSSIAN_ONLY)) {
                    faults.push(format!("{name}:{}: a letter Ukrainian lacks outside comments: {}", n + 1, line.trim()));
                }
            }
        }
    }
    faults.extend(allowed.iter().filter(|a| !seen.contains(a.0)).map(|a| format!("{}: in the allow-list but not a public text file", a.0)));
    faults
}

#[test]
fn no_public_file_holds_a_letter_ukrainian_lacks_outside_comments() {
    let list = std::fs::read_to_string(root().join(LIST)).unwrap();
    assert_eq!(letter_faults(&root(), &list, &ALLOWED), Vec::<String>::new());
}

#[test]
fn a_planted_letter_fails_and_a_commented_one_passes() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("public-letters");
    let _ = std::fs::remove_dir_all(&dir);
    for d in ["remake/x/src", "tools/y", "tools/screen/tests"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let rust = [
        "const A: &str = \"ы\";",
        "const B: &str = r#\"э\"#;",
        "const C: char = 'ъ';",
        "// ё in a line comment",
        "/* Ё in a block comment */ const D: &str = \"ok\";",
        "/// ы in a doc comment",
        "const E: &str = \"// Ы\";",
    ];
    std::fs::write(dir.join("remake/x/src/lib.rs"), rust.join("\n")).unwrap();
    std::fs::write(dir.join("tools/y/notes.tsv"), "a\tё\n").unwrap();
    std::fs::write(dir.join("tools/y/counted.rs"), "const F: &str = \"ыы\";").unwrap();
    std::fs::write(dir.join("tools/screen/tests/bank.txt"), "ы").unwrap();
    std::fs::write(dir.join("tools/y/data.bin"), [0xFFu8, 0xEB]).unwrap();
    let list = "remake/**\ntools/**\n!tools/screen/tests/bank.*\n";
    let at = |n: &str, line: usize, text: &str| format!("{n}:{line}: a letter Ukrainian lacks outside comments: {text}");
    let lib = "remake/x/src/lib.rs";
    let mut want = vec![at(lib, 1, rust[0]), at(lib, 2, rust[1]), at(lib, 3, rust[2]), at(lib, 7, rust[6]), at("tools/y/notes.tsv", 1, "a\tё")];
    assert_eq!(letter_faults(&dir, list, &[("tools/y/counted.rs", 2, "r")]), want);
    want.insert(0, "tools/y/counted.rs: 2 letters Ukrainian lacks outside comments, the allow-list says 1".to_string());
    want.push("tools/z.rs: in the allow-list but not a public text file".to_string());
    let mut got = letter_faults(&dir, list, &[("tools/y/counted.rs", 1, "r"), ("tools/z.rs", 0, "r")]);
    got.sort();
    want.sort();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, want);
}

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !('\u{400}'..='\u{4ff}').contains(&c)).filter(|w| w.chars().count() >= 4).map(str::to_lowercase)
}

fn russian_only_words(ru_tsv: &str, uk_parts: &[String]) -> BTreeSet<String> {
    let uk: BTreeSet<String> = uk_parts.iter().flat_map(|p| p.lines().filter_map(|l| l.split('\t').nth(2)).flat_map(words).collect::<Vec<_>>()).collect();
    ru_tsv.lines().filter_map(|l| l.split('\t').nth(1)).flat_map(words).filter(|w| !uk.contains(w)).collect()
}

fn word_faults(texts: &[(String, String)], russian: &BTreeSet<String>) -> Vec<String> {
    let mut faults = vec![];
    for (name, text) in texts {
        for (n, line) in text.lines().enumerate() {
            let hits: BTreeMap<String, ()> = words(line).filter(|w| russian.contains(w)).map(|w| (w, ())).collect();
            if !hits.is_empty() {
                faults.push(format!("{name}:{}: {:?}", n + 1, hits.keys().collect::<Vec<_>>()));
            }
        }
    }
    faults
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn no_public_file_uses_a_word_only_the_original_has_outside_comments() {
    let cat = root().join("spec/catalogue");
    let read = |p: PathBuf| std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let parts: Vec<String> = ["part1.tsv", "part2.tsv", "part3.tsv", "remake.tsv"].map(|n| read(cat.join(n))).into();
    let mut russian = russian_only_words(&read(cat.join("ru.tsv")), &parts);
    for w in UKRAINIAN_TOO {
        assert!(russian.remove(w), "{w} is no longer a word only ru.tsv holds: drop it from UKRAINIAN_TOO");
    }
    let list = read(root().join(LIST));
    assert_eq!(word_faults(&public_texts(&root(), &list), &russian), Vec::<String>::new());
}

#[test]
fn the_word_scan_finds_russian_only_words_and_skips_shared_ones() {
    let ru = "id\tru\na\tАбвгд Банк\nb\tЖук\n";
    let parts = ["id\taddr\tuk\tcontext\tspeaker\na\t0\tБанк\tx\ts\n".to_string()];
    let russian = russian_only_words(ru, &parts);
    assert_eq!(russian, BTreeSet::from(["абвгд".to_string()]));
    let texts = [("f.rs".to_string(), "x\n\"абвгд банк жук\"\n".to_string())];
    assert_eq!(word_faults(&texts, &russian), ["f.rs:2: [\"абвгд\"]"]);
}
