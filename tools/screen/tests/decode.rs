// Fixture: ST0's final screen (run I, dump 19, first 4000 bytes). Expected files were made with Python's cp866 codec.
const DUMP: &[u8] = include_bytes!("bank.bin");

#[test]
fn bank_screen_text_and_attributes() {
    let s = screen::decode(DUMP).unwrap();
    assert_eq!(s.text_block(), include_str!("bank.txt"));
    assert_eq!(s.attr_block(), include_str!("bank.attrs"));
    assert!(s.text[4].contains("Сегодня : 1-Jan-2000"));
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
