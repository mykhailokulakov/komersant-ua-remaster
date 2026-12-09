use std::fs;
use std::path::{Path, PathBuf};

fn re() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../re")
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e} (an input is missing)", p.display()))
}

fn seg_off(lin: u32) -> String {
    let segs = read(&re().join("segments.tsv"));
    let seg = segs.lines().filter(|l| !l.starts_with('#')).filter_map(|l| u32::from_str_radix(l.split('\t').next()?, 16).ok()).filter(|s| s * 16 <= lin).max().unwrap();
    format!("{seg:04X}:{:04X}", lin - seg * 16)
}

fn keypressed_sites() -> Vec<(String, bool)> {
    let mut sites = vec![];
    let mut files: Vec<_> = fs::read_dir(re().join("asm")).expect("input re/asm is missing").flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files.iter().filter(|p| p.extension().is_some_and(|x| x == "asm")) {
        let text = read(f);
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            assert!(!l.contains("int 0x16"), "{}: game code calls INT 16h itself: {l}", f.display());
            if !l.ends_with("lcall Crt.KeyPressed") {
                continue;
            }
            let at = l.split_whitespace().next().unwrap();
            let lin = u32::from_str_radix(at, 16).unwrap();
            let next = &lines[i + 1..(i + 7).min(lines.len())];
            let drain = next.iter().any(|n| n.ends_with("call U0DB6.ReadKeyExt")) && next.iter().any(|n| n.ends_with(&format!("jmp 0x{lin:x}")));
            sites.push((seg_off(lin), drain));
        }
    }
    sites
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_flush_at_0db6_0940_is_the_only_drain_loop_and_vclock_answers_none_there_only() {
    let sites = keypressed_sites();
    let all: Vec<&str> = sites.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(all, ["0000:1A45", "0000:599A", "05D0:44EA", "0AB6:0BBB", "0AB6:1F27", "0DB6:0940", "0DB6:3888"], "the seven KeyPressed sites");
    let drains: Vec<&str> = sites.iter().filter(|s| s.1).map(|s| s.0.as_str()).collect();
    assert_eq!(drains, ["0DB6:0940"]);
    assert_eq!(vclock::FLUSH_RET, 0x0940 + 5);
    assert_eq!(vclock::FLUSH_CS_BELOW_CRT, 0x1400 - 0x0DB6);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn crt_keypressed_and_readkey_are_the_code_the_feed_frame_rests_on() {
    let img = fs::read(re().join("image.bin")).expect("input re/image.bin is missing");
    let crt = |off: usize, len: usize| &img[0x14000 + off..0x14000 + off + len];
    assert_eq!(crt(0x2FA, 0x12), [0x80, 0x3E, 0xFB, 0x48, 0x00, 0x75, 0x08, 0xB4, 0x01, 0xCD, 0x16, 0xB0, 0x00, 0x74, 0x02, 0xB0, 0x01, 0xCB]);
    assert_eq!(vclock::KEYPRESSED_RET, 0x0303 + 2);
    assert_eq!(
        crt(0x30C, 0x22),
        [
            0xA0, 0xFB, 0x48, 0xC6, 0x06, 0xFB, 0x48, 0x00, 0x0A, 0xC0, 0x75, 0x12, 0x32, 0xE4, 0xCD, 0x16, 0x0A, 0xC0, 0x75, 0x0A, 0x88, 0x26,
            0xFB, 0x48, 0x0A, 0xE4, 0x75, 0x02, 0xB0, 0x03, 0xE8, 0x18, 0xFE, 0xCB
        ]
    );
    assert_eq!(crt(0x145, 0x19), [0x80, 0x3E, 0xFC, 0x48, 0x00, 0x75, 0x01, 0xC3, 0xC6, 0x06, 0xFC, 0x48, 0x00, 0xB4, 0x01, 0xCD, 0x16, 0x74, 0x06, 0xB4, 0x00, 0xCD, 0x16, 0xEB, 0xF4]);
    let ints: Vec<usize> = (0x14000..0x14620).filter(|&i| img[i..i + 2] == [0xCD, 0x16]).map(|i| i - 0x14000).collect();
    assert_eq!(ints, [0x154, 0x15A, 0x303, 0x31A]);
    let far = |off: u16| -> Vec<usize> { (0..0x14000).filter(|&i| img[i] == 0x9A && img[i + 1..i + 5] == [off as u8, (off >> 8) as u8, 0x00, 0x14]).collect() };
    assert_eq!(far(0x030C), [0xDD52, 0xDD60]);
    assert!(far(0x030C).iter().all(|&i| (0xDB60 + 0x01E4..0xDB60 + 0x0233).contains(&i)));
    assert_eq!(far(0x02FA), [0x1A45, 0x599A, 0xA1EA, 0xB71B, 0xCA87, 0xE4A0, 0x113E8]);
}
