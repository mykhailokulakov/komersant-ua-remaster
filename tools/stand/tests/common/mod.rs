use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

pub fn lock() -> File {
    let p = Path::new(&std::env::var("HOME").unwrap_or_default()).join("work/agent-tmp/.stand-test.lock");
    let p = if p.parent().is_some_and(Path::is_dir) { p } else { std::env::temp_dir().join(".stand-test.lock") };
    let f = OpenOptions::new().write(true).create(true).truncate(false).open(&p).unwrap();
    f.lock().unwrap();
    f
}

pub fn placeholder_original(dir: &Path) -> PathBuf {
    let original = dir.join("original");
    std::fs::create_dir(&original).unwrap();
    std::fs::write(original.join("COMERSNT.EXE"), b"abc").unwrap();
    original
}

pub struct Scratch(pub PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
