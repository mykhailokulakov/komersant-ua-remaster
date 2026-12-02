//! Shared by the stand tests that start stub emulators.
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

/// One lock for every stand test of every worktree (a fixed path outside the repo): stubs of two `cargo test` runs never overlap.
/// Held until dropped; the OS releases it if the test dies.
pub fn lock() -> File {
    // the shared path when this host has the agent directory, else the temp dir (the lock then covers this user's runs only)
    let p = Path::new(&std::env::var("HOME").unwrap_or_default()).join("work/agent-tmp/.stand-test.lock");
    let p = if p.parent().is_some_and(Path::is_dir) { p } else { std::env::temp_dir().join(".stand-test.lock") };
    let f = OpenOptions::new().write(true).create(true).truncate(false).open(&p).unwrap();
    f.lock().unwrap();
    f
}

/// A scratch directory that is removed when dropped, also when the test fails.
pub struct Scratch(pub PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
