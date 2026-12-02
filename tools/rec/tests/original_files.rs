use std::path::Path;

fn load_all() -> Vec<rec::Row> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../original");
    (0..10)
        .flat_map(|n| {
            let path = dir.join(format!("COMERS{n:02}.REC"));
            let bytes = std::fs::read(&path).unwrap();
            rec::parse(&bytes).unwrap_or_else(|e| panic!("{}: {e:?}", path.display()))
        })
        .collect()
}

#[test]
fn parses_all_ten_files_and_finds_known_names_and_dates() {
    let entries = load_all();
    assert_eq!(entries.len(), 10 * rec::RECORD_COUNT);
    for want in ["roma", "BORIS"] {
        assert!(entries.iter().any(|e| e.name == want), "name {want}");
    }
    assert!(entries.iter().any(|e| e.date == "24-12-92"));
}

#[test]
fn decodes_cp866_names() {
    assert!(load_all().iter().any(|e| e.name == "Виктор"));
}

#[test]
fn rejects_wrong_size_and_bad_string_length() {
    assert_eq!(rec::parse(&[0; 10]), Err(rec::RecError::BadSize(10)));
    let mut b = vec![0u8; rec::FILE_SIZE];
    b[0] = 11;
    assert!(matches!(
        rec::parse(&b),
        Err(rec::RecError::BadStringLength { record: 0, .. })
    ));
}

#[test]
fn score_is_sorted_descending_in_each_file() {
    let entries = load_all();
    for file in entries.chunks(rec::RECORD_COUNT) {
        assert!(file.windows(2).all(|w| w[0].score >= w[1].score));
    }
    assert!(entries
        .iter()
        .any(|e| e.score > 0 && e.time > 0 && e.grobl != [0; 6]));
}

#[test]
fn fields_are_read_from_the_documented_offsets() {
    let mut b = vec![0u8; rec::FILE_SIZE];
    b[0] = 2;
    b[1..3].copy_from_slice(b"ab");
    b[0x0B..0x11].copy_from_slice(&[1; 6]);
    b[0x11..0x17].copy_from_slice(&[2; 6]);
    b[0x17..0x1D].copy_from_slice(&[3; 6]);
    b[0x1D..0x21].copy_from_slice(&[4, 3, 2, 1]);
    b[0x21..0x23].copy_from_slice(&[5, 0]);
    b[0x23] = 1;
    b[0x24] = b'd';
    let e = &rec::parse(&b).unwrap()[0];
    assert_eq!(
        (e.name.as_str(), e.grobl, e.land, e.oil),
        ("ab", [1; 6], [2; 6], [3; 6])
    );
    assert_eq!((e.time, e.score, e.date.as_str()), (0x0102_0304, 5, "d"));
}

#[test]
fn a_name_with_terminal_escapes_comes_out_with_no_control_byte() {
    for name in [&b"\x1b]0;pwned\x07"[..], &b"\x1b]0;pwned\x07\x1b[2J"[..]] {
        let mut rec = vec![0u8; rec::FILE_SIZE];
        let n = name.len().min(10);
        rec[0] = n as u8;
        rec[1..=n].copy_from_slice(&name[..n]);
        let got = rec::parse(&rec).unwrap()[0].name.clone();
        assert!(got.chars().all(|c| !c.is_control()), "{got:?}");
    }
}
