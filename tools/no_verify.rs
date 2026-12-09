
pub fn gate(value: Option<&str>) -> Result<bool, String> {
    match value {
        Some("1") => Ok(true),
        None | Some("") => Ok(false),
        Some(v) => Err(format!("KOMERSANT_NO_VERIFY is {v:?}: set it to 1 to skip the tests that read private files, or leave it unset")),
    }
}

pub fn main() {
    println!("cargo::rustc-check-cfg=cfg(no_verify)");
    println!("cargo::rerun-if-env-changed=KOMERSANT_NO_VERIFY");
    let value = std::env::var_os("KOMERSANT_NO_VERIFY").map(|v| v.to_string_lossy().into_owned());
    match gate(value.as_deref()) {
        Ok(true) => println!("cargo::rustc-cfg=no_verify"),
        Ok(false) => {}
        Err(e) => panic!("{e}"),
    }
}
