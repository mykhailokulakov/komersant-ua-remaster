//! The feed's "none" answer against the listing (KOM-164 test 2, R2-N2): the drain loops among the game's `Crt.KeyPressed`
//! callers, and the Crt code VCLOCK's frame test rests on. Reads `re/asm/*.asm` and `re/image.bin` (run `tools/regen.sh`).
use std::fs;
use std::path::{Path, PathBuf};

fn re() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../re")
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e} (run tools/regen.sh)", p.display()))
}

/// Linear address to `SEG:OFF` in the segment of `re/segments.tsv` that holds it.
fn seg_off(lin: u32) -> String {
    let segs = read(&re().join("segments.tsv"));
    let seg = segs.lines().filter(|l| !l.starts_with('#')).filter_map(|l| u32::from_str_radix(l.split('\t').next()?, 16).ok()).filter(|s| s * 16 <= lin).max().unwrap();
    format!("{seg:04X}:{:04X}", lin - seg * 16)
}

/// Every `lcall Crt.KeyPressed` of the listing, with whether it is a drain: its "pressed" path reads a key with `ReadKeyExt`
/// and jumps back to the `KeyPressed` call (`while KeyPressed do ReadKeyExt`), so a key typed ahead is read and thrown away.
fn keypressed_sites() -> Vec<(String, bool)> {
    let mut sites = vec![];
    let mut files: Vec<_> = fs::read_dir(re().join("asm")).expect("re/asm (run tools/regen.sh)").flatten().map(|e| e.path()).collect();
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
fn the_flush_at_0db6_0940_is_the_only_drain_loop_and_vclock_answers_none_there_only() {
    let sites = keypressed_sites();
    let all: Vec<&str> = sites.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(all, ["0000:1A45", "0000:599A", "05D0:44EA", "0AB6:0BBB", "0AB6:1F27", "0DB6:0940", "0DB6:3888"], "the seven KeyPressed sites (R2-N2)");
    let drains: Vec<&str> = sites.iter().filter(|s| s.1).map(|s| s.0.as_str()).collect();
    assert_eq!(drains, ["0DB6:0940"]);
    // VCLOCK recognises the drain by the return address of its 5-byte lcall, in its segment, seen from Crt's CS
    assert_eq!(vclock::FLUSH_RET, 0x0940 + 5);
    assert_eq!(vclock::FLUSH_CS_BELOW_CRT, 0x1400 - 0x0DB6);
}

#[test]
fn crt_keypressed_and_readkey_are_the_code_the_feed_frame_rests_on() {
    let img = fs::read(re().join("image.bin")).expect("re/image.bin (run tools/regen.sh)");
    let crt = |off: usize, len: usize| &img[0x14000 + off..0x14000 + off + len];
    // KeyPressed 1400:02FA: no frame; DS:48FB (pending scan code) set answers true without INT 16h; else int 16h AH=01h at
    // 1400:0303, so the handler sees [sp] = 0305, [sp+2] Crt's CS, [sp+4] flags, [sp+6] and [sp+8] KeyPressed's caller
    assert_eq!(crt(0x2FA, 0x12), [0x80, 0x3E, 0xFB, 0x48, 0x00, 0x75, 0x08, 0xB4, 0x01, 0xCD, 0x16, 0xB0, 0x00, 0x74, 0x02, 0xB0, 0x01, 0xCB]);
    assert_eq!(vclock::KEYPRESSED_RET, 0x0303 + 2);
    // ReadKey 1400:030C: the pending scan code first, else int 16h AH=00h at 1400:031A; an extended key (AL=0) keeps AH in
    // DS:48FB, so it is one AH=00h read; then the Ctrl-Break check (call 1400:0145)
    assert_eq!(
        crt(0x30C, 0x22),
        [
            0xA0, 0xFB, 0x48, 0xC6, 0x06, 0xFB, 0x48, 0x00, 0x0A, 0xC0, 0x75, 0x12, 0x32, 0xE4, 0xCD, 0x16, 0x0A, 0xC0, 0x75, 0x0A, 0x88, 0x26,
            0xFB, 0x48, 0x0A, 0xE4, 0x75, 0x02, 0xB0, 0x03, 0xE8, 0x18, 0xFE, 0xCB
        ]
    );
    // the Ctrl-Break drain (1400:0152-015C) runs only when DS:48FC is set (INT 1Bh, 1400:012F); a stand stop there fails the run
    assert_eq!(crt(0x145, 0x19), [0x80, 0x3E, 0xFC, 0x48, 0x00, 0x75, 0x01, 0xC3, 0xC6, 0x06, 0xFC, 0x48, 0x00, 0xB4, 0x01, 0xCD, 0x16, 0x74, 0x06, 0xB4, 0x00, 0xCD, 0x16, 0xEB, 0xF4]);
    // the only INT 16h calls in Crt, and nowhere else in the image's code
    let ints: Vec<usize> = (0x14000..0x14620).filter(|&i| img[i..i + 2] == [0xCD, 0x16]).map(|i| i - 0x14000).collect();
    assert_eq!(ints, [0x154, 0x15A, 0x303, 0x31A]);
    // far calls to ReadKey are the two inside ReadKeyExt (0DB6:01E4-0233), so DS:48FB is 0 whenever the flush runs
    let far = |off: u16| -> Vec<usize> { (0..0x14000).filter(|&i| img[i] == 0x9A && img[i + 1..i + 5] == [off as u8, (off >> 8) as u8, 0x00, 0x14]).collect() };
    assert_eq!(far(0x030C), [0xDD52, 0xDD60]);
    assert!(far(0x030C).iter().all(|&i| (0xDB60 + 0x01E4..0xDB60 + 0x0233).contains(&i)));
    assert_eq!(far(0x02FA), [0x1A45, 0x599A, 0xA1EA, 0xB71B, 0xCA87, 0xE4A0, 0x113E8]);
}
