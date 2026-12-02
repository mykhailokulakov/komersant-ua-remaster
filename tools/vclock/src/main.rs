//! usage: vclock OUT.COM [WORD...]   (hex BIOS key words, scan * 256 + ASCII; none builds the clock that chains INT 16h)
fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("usage: vclock OUT.COM [WORD...]");
    let keys: Vec<u16> = args.map(|a| u16::from_str_radix(&a, 16).expect("a key word is 1-4 hex digits")).collect();
    std::fs::write(&out, vclock::build(&keys)).expect("write failed");
}
