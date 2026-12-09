use catalogue::{Parts, SCREEN_IMAGE_FILE};
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(windows)]
use std::os::windows::fs::symlink_file as symlink;
use std::{fs, path::{Path, PathBuf}};

fn scratch(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base = std::env::temp_dir().join(format!("{tag}-{}", std::process::id()));
    let dir = base.join("catalogue");
    fs::create_dir_all(&dir).unwrap();
    let decoy = base.join("decoy");
    fs::write(&decoy, "").unwrap();
    (base, dir, decoy)
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(false)
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn a_symlink_at_the_temp_name_is_not_followed() {
    let (base, dir, decoy) = scratch("cat-symlink");
    symlink(&decoy, dir.join(".part1.tsv.tmp")).unwrap();
    let result = catalogue::write(&dir, &Parts::default());
    let (decoy_len, part1_is_link) = (fs::metadata(&decoy).unwrap().len(), is_link(&dir.join("part1.tsv")));
    fs::remove_dir_all(&base).unwrap();
    assert!(result.is_err(), "write followed or replaced the link");
    assert_eq!(decoy_len, 0, "the decoy received the TSV");
    assert!(!part1_is_link);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_symlink_at_the_screen_image_name_is_replaced_not_followed() {
    let (base, dir, decoy) = scratch("cat-image-link");
    symlink(&decoy, dir.join(SCREEN_IMAGE_FILE)).unwrap();
    let result = catalogue::write_screen_image(&root(), &dir);
    let (decoy_len, image_is_link, image) =
        (fs::metadata(&decoy).unwrap().len(), is_link(&dir.join(SCREEN_IMAGE_FILE)), fs::read(dir.join(SCREEN_IMAGE_FILE)));
    fs::remove_dir_all(&base).unwrap();
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(decoy_len, 0, "the decoy received the image");
    assert!(!image_is_link, "the image name is still a link");
    let picture = fs::read(root().join("re/image.bin")).expect("input re/image.bin is missing")[0x0cbbb..0x0cbbb + 4000].to_vec();
    assert_eq!(image.unwrap(), picture);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn a_symlink_at_the_screen_image_temp_name_is_not_followed() {
    fs::metadata(root().join("re/image.bin")).expect("input re/image.bin is missing");
    let (base, dir, decoy) = scratch("cat-image-temp-link");
    symlink(&decoy, dir.join(format!(".{SCREEN_IMAGE_FILE}.tmp"))).unwrap();
    let result = catalogue::write_screen_image(&root(), &dir);
    let (decoy_len, image_exists) = (fs::metadata(&decoy).unwrap().len(), dir.join(SCREEN_IMAGE_FILE).exists());
    fs::remove_dir_all(&base).unwrap();
    assert!(result.is_err(), "write_screen_image followed or replaced the temp link");
    assert_eq!(decoy_len, 0, "the decoy received the image");
    assert!(!image_exists, "an image was written although its temp name was taken");
}
