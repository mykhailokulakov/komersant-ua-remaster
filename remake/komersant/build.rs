//! The build the debug log names (KOM-263 Q5): the short git commit, `-dirty` with uncommitted changes to tracked files, or
//! `unknown` without git.
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let build = match git(&["rev-parse", "--short", "HEAD"]) {
        Some(hash) if git(&["status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| !s.is_empty()) => format!("{hash}-dirty"),
        Some(hash) => hash,
        None => "unknown".into(),
    };
    println!("cargo:rustc-env=KOMERSANT_BUILD={build}");
    // a commit moves HEAD's ref and rewrites the index; a worktree has its own HEAD and index
    for path in ["HEAD", "index"] {
        if let Some(p) = git(&["rev-parse", "--path-format=absolute", "--git-path", path]) {
            println!("cargo:rerun-if-changed={p}");
        }
    }
    if let Some(head) = git(&["symbolic-ref", "-q", "HEAD"]).and_then(|r| git(&["rev-parse", "--path-format=absolute", "--git-path", &r])) {
        println!("cargo:rerun-if-changed={head}");
    }
}
