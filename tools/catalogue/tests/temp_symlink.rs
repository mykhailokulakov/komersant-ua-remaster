//! hunt-5 F7 (KOM-63): `write` must not follow a link planted at its temp name.
use catalogue::Parts;
use std::{fs, os::unix::fs::symlink};

#[test]
fn a_symlink_at_the_temp_name_is_not_followed() {
    let base = std::env::temp_dir().join(format!("cat-symlink-{}", std::process::id()));
    let dir = base.join("catalogue");
    fs::create_dir_all(&dir).unwrap();
    let decoy = base.join("decoy");
    fs::write(&decoy, "").unwrap();
    symlink(&decoy, dir.join(".part1.tsv.tmp")).unwrap();
    let result = catalogue::write(&dir, &Parts::default());
    let (decoy_len, part1_is_link) = (
        fs::metadata(&decoy).unwrap().len(),
        fs::symlink_metadata(dir.join("part1.tsv")).map(|m| m.file_type().is_symlink()).unwrap_or(false),
    );
    fs::remove_dir_all(&base).unwrap();
    assert!(result.is_err(), "write followed or replaced the link");
    assert_eq!(decoy_len, 0, "the decoy received the TSV");
    assert!(!part1_is_link);
}
