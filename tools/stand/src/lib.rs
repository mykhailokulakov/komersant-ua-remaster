mod script;
pub use script::{parse, Script};
#[cfg(unix)]
mod runner;
#[cfg(unix)]
pub use runner::*;

use std::path::Path;

pub fn sha256(path: &Path) -> String {
    std::fs::read(path).map(|bytes| sha256::hex(&bytes)).unwrap_or_else(|_| "unknown".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn sha256_of_a_file_is_its_bytes_hash() {
        let d = std::env::temp_dir().join(format!("stand-sha-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir(&d).unwrap();
        fs::write(d.join("ABC.BIN"), b"abc").unwrap();
        assert_eq!(sha256(&d.join("ABC.BIN")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256(&d.join("NOFILE.EXE")), "unknown");
        fs::remove_dir_all(&d).unwrap();
    }
}
