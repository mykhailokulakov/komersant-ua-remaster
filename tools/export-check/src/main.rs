use std::path::Path;
use std::process::{exit, Command};

fn files(dir: &Path, root: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let p = e.unwrap_or_else(|e| panic!("{}: {e}", dir.display())).path();
        if p.is_dir() && p.file_name() != Some(".git".as_ref()) {
            files(&p, root, out);
        } else if p.extension().is_some_and(|x| x == "rs" || x == "toml") {
            out.push(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, repo, dir] = args.as_slice() else {
        eprintln!("usage: export-check REPO DIR");
        exit(2);
    };
    let dir = Path::new(dir);
    let stamp = dir.join("EXPORTED_FROM");
    let commit = std::fs::read_to_string(&stamp).unwrap_or_else(|e| panic!("{}: {e}", stamp.display())).trim().to_string();
    let mut names = vec![];
    files(dir, dir, &mut names);
    names.sort();
    let mut faults = vec![];
    for name in &names {
        let export = std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let shown = Command::new("git").args(["-C", repo, "show", &format!("{commit}:{name}")]).output().expect("git runs");
        if !shown.status.success() {
            faults.push(format!("{name}: no such file at {commit}"));
            continue;
        }
        let source = String::from_utf8(shown.stdout).unwrap_or_else(|_| panic!("{name}: the source is not UTF-8"));
        let found = if name.ends_with(".rs") { export_check::rust_faults(&source, &export) } else { export_check::toml_faults(&source, &export) };
        faults.extend(found.into_iter().map(|f| format!("{name}: {f}")));
    }
    faults.iter().for_each(|f| println!("{f}"));
    if !faults.is_empty() {
        exit(1);
    }
    println!("export-check ok: {} files against {commit}", names.len());
}
