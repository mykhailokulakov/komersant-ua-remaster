fn fixture(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn bank_screen_text_and_attributes() {
    let s = screen::decode(&fixture("bank.bin")).unwrap();
    assert_eq!(s.text_block(), String::from_utf8(fixture("bank.txt")).unwrap());
    assert_eq!(s.attr_block(), String::from_utf8(fixture("bank.attrs")).unwrap());
    assert!(s.text[4].contains(&format!("{} 1-{}-2000", russian("str_0000_10e3"), russian("ds_0568"))));
}

fn russian(id: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/catalogue/ru.tsv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let row = text.lines().find_map(|l| l.strip_prefix(id)?.strip_prefix('\t').map(String::from));
    row.unwrap_or_else(|| panic!("{}: no row {id}", path.display()))
}

#[test]
fn ukrainian_letters_and_control_bytes() {
    let mut d = vec![b' '; screen::SCREEN_BYTES];
    for (i, b) in [0xF2u8, 0xF5, 0x01, 0x80].iter().enumerate() {
        d[i * 2] = *b;
    }
    let s = screen::decode(&d).unwrap();
    assert!(s.text[0].starts_with("Єї А"));
}

#[test]
fn short_dump_is_an_error() {
    assert_eq!(screen::decode(&[0; 100]), Err(screen::TooShort(100)));
}
