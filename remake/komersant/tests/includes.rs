use std::path::{Component, Path, PathBuf};

#[path = "support/files.rs"]
mod files;
#[path = "support/public.rs"]
mod public;
use files::rust_files;
use public::{glob, is_public, strip_comments};

const LIST: &str = "tools/public-files.txt";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn includes(code: &str) -> Vec<(usize, Option<&str>)> {
    let is_ident = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut found = vec![];
    for name in [concat!("include_", "str"), concat!("include_", "bytes")] {
        for (at, _) in code.match_indices(name) {
            let before = code[..at].chars().next_back();
            let after = code[at + name.len()..].chars().next();
            if before.is_some_and(is_ident) || after.is_some_and(is_ident) {
                continue;
            }
            let line = code[..at].matches('\n').count() + 1;
            found.push((at, line, literal(&code[at + name.len()..])));
        }
    }
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|(_, line, lit)| (line, lit)).collect()
}

fn literal(rest: &str) -> Option<&str> {
    let rest = rest.trim_start().strip_prefix('!')?.trim_start();
    let close = match rest.chars().next()? {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        _ => return None,
    };
    let (lit, tail) = rest[1..].trim_start().strip_prefix('"')?.split_once('"')?;
    let tail = tail.trim_start();
    let tail = tail.strip_prefix(',').map_or(tail, str::trim_start);
    (!lit.contains('\\') && tail.starts_with(close)).then_some(lit)
}

fn target(root: &Path, file: &Path, lit: &str) -> Result<String, String> {
    let mut parts: Vec<String> = vec![];
    let rel = file.parent().unwrap().strip_prefix(root).unwrap();
    for c in rel.join(lit).components() {
        match c {
            Component::Normal(s) => parts.push(s.to_string_lossy().into()),
            Component::ParentDir => {
                parts.pop().ok_or_else(|| format!("{lit} leaves the repository"))?;
            }
            Component::CurDir => {}
            _ => return Err(format!("{lit} is not a relative path")),
        }
    }
    Ok(parts.join("/"))
}

fn repo_name(rel: &Path) -> String {
    rel.to_string_lossy().replace('\\', "/")
}

fn offences(root: &Path, list: &str) -> Vec<String> {
    let mut files = vec![];
    for d in ["remake", "tools"] {
        rust_files(&root.join(d), &mut files);
    }
    files.sort();
    let mut out = vec![];
    for f in &files {
        let source = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        let name = repo_name(f.strip_prefix(root).unwrap());
        for (line, lit) in includes(&strip_comments(&source)) {
            let why = match lit.map(|lit| target(root, f, lit)) {
                None => "cannot read a plain string literal path here, so it is refused".to_string(),
                Some(Ok(t)) if is_public(list, &t) => continue,
                Some(Ok(t)) => format!("{t} is not in {LIST}"),
                Some(Err(why)) => why,
            };
            out.push(format!("{name}:{line}: {why}"));
        }
    }
    out
}

#[test]
fn every_include_names_a_public_file() {
    let list = std::fs::read_to_string(root().join(LIST)).unwrap();
    assert_eq!(offences(&root().canonicalize().unwrap(), &list), Vec::<String>::new());
}

#[test]
fn the_catalogues_private_files_are_off_the_list() {
    let list = std::fs::read_to_string(root().join(LIST)).unwrap();
    for p in ["spec/catalogue/ru.tsv", "spec/catalogue/context-ru.tsv", "spec/catalogue/not-text.tsv", "tools/screen/tests/bank.bin"] {
        assert!(!is_public(&list, p), "{p} is private");
    }
    assert!(is_public(&list, "spec/catalogue/part1.tsv"));
}

#[test]
fn the_list_reads_globs_and_exceptions() {
    let list = "# c\nremake/**\ntools/**\n!tools/screen/tests/bank.*\nspec/catalogue/part1.tsv\n";
    for p in ["remake/a/b.rs", "tools/screen/tests/decode.rs", "spec/catalogue/part1.tsv"] {
        assert!(is_public(list, p), "{p}");
    }
    for p in ["tools/screen/tests/bank.bin", "spec/catalogue/ru.tsv", "spec/catalogue/part1.tsvx", "remake", "remakex/a.rs", "# c"] {
        assert!(!is_public(list, p), "{p}");
    }
    assert!(glob("a/*.bin", "a/x.bin") && !glob("a/*.bin", "a/b/x.bin") && glob("a/b*", "a/b"));
}

#[test]
fn a_windows_path_is_named_with_slashes() {
    assert_eq!(repo_name(Path::new(r"remake\x\src\lib.rs")), "remake/x/src/lib.rs");
    assert_eq!(repo_name(Path::new("remake/x/src/lib.rs")), "remake/x/src/lib.rs");
}

#[test]
fn a_planted_include_off_the_list_fails() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("public-includes");
    let _ = std::fs::remove_dir_all(&dir);
    let src = dir.join("remake/x/src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(dir.join("tools")).unwrap();
    let (runs, part1) = (r#""../../../spec/stand/runs/r/dumps/00.bin""#, r#""../../../spec/catalogue/part1.tsv""#);
    let lines = [
        format!("const A: &[u8] = INC_bytes!({runs});"),
        r#"const A: &str = INC_str!(concat!("../../../", "x"));"#.to_string(),
        r#"const A: &str = INC_str!("../../../../x");"#.to_string(),
        format!("const A: &str = INC_str!( {part1} );"),
        r#"const A: &[u8] = INC_bytes!("../../../tools/screen/tests/bank.bin");"#.to_string(),
        format!("const A: &[u8] = INC_bytes! ({runs});"),
        format!("const A: &[u8] = INC_bytes![{runs}];"),
        format!("const A: &str = INC_str!{{{runs}}};"),
        format!("const A: &str = INC_str!\n    ({runs});"),
        format!("const A: &[u8] = INC_bytes ! ({runs});"),
        format!("const A: &str = INC_str![{part1}];"),
        format!("const A: &str = INC_str!{{{part1});"),
        format!("const A: &[u8] = INC_bytes /* c */ !({runs});"),
        format!("const A: &[u8] = INC_bytes!/* c */({runs});"),
        format!("const A: &[u8] = INC_bytes! // c\n    ({runs});"),
        "use std::INC_bytes as inc;".to_string(),
        "fn my_INC_str() {} fn INC_strs() {}".to_string(),
        "// INC_bytes!(\"../../../re/x\") /* INC_str!(\"../../../re/y\") */".to_string(),
        format!("const A: &str = INC_str!({part1},);"),
        r#"const T: &str = "INC_bytes";"#.to_string(),
        format!(r#"const S: &str = "/* //"; const A: &str = INC_str!({runs});"#),
        format!(r#"const Q: char = '"'; const A: &str = INC_str!({runs});"#),
        format!("/* a /* b */ INC_str!({runs}) */ const A: &str = INC_str!({runs});"),
    ];
    let body = lines.join("\n").replace("INC_", concat!("include", "_"));
    std::fs::write(src.join("lib.rs"), body).unwrap();
    let list = "remake/**\ntools/**\n!tools/screen/tests/bank.*\nspec/catalogue/part1.tsv\n";
    let got = offences(&dir, list);
    std::fs::remove_dir_all(&dir).unwrap();
    let off = |line: usize, why: &str| format!("remake/x/src/lib.rs:{line}: {why}");
    let private = |line: usize| off(line, "spec/stand/runs/r/dumps/00.bin is not in tools/public-files.txt");
    let unread = |line: usize| off(line, "cannot read a plain string literal path here, so it is refused");
    assert_eq!(
        got,
        [
            private(1),
            unread(2),
            off(3, "../../../../x leaves the repository"),
            off(5, "tools/screen/tests/bank.bin is not in tools/public-files.txt"),
            private(6),
            private(7),
            private(8),
            private(9),
            private(11),
            unread(13),
            private(14),
            private(15),
            private(16),
            unread(18),
            unread(22),
            private(23),
            private(24),
            private(25),
        ]
    );
}
