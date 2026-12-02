//! The input-script format (documented in docs/rules/build-process.md § Stand).

#[derive(Debug, PartialEq)]
pub struct Script {
    /// Four bytes written, in order, to DS:1D08 at every Randomize return; `None` leaves the host-clock seed.
    pub seed: Option<[u8; 4]>,
    pub wait: f64,
    pub pace: f64,
    pub keys: Vec<String>,
    pub dump_start: f64,
    pub dump_every: f64,
    pub dump_count: u32,
    /// Expected decoded text of the last dump: a file under the script's directory.
    pub final_screen: Option<String>,
    /// `memdump SEG:OFF LEN FILE`: taken with every screen dump, kept as `record/dumps/NN.FILE`.
    pub memdumps: Vec<MemDump>,
    /// `feed`: VCLOCK hands the keys out when the game reads them, and the stand dumps at every read (dump k after k keys).
    pub feed: bool,
}

#[derive(Debug, PartialEq, Clone)]
pub struct MemDump {
    /// `None` is `DS`, read once at the first Randomize stop (needs a seed).
    pub seg: Option<u16>,
    pub off: u16,
    pub len: usize,
    pub name: String,
}

fn memdump(w: &[&str]) -> Result<MemDump, String> {
    let hex = |h: &str| (!h.is_empty() && h.len() <= 4 && h.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u16::from_str_radix(h, 16).unwrap());
    let bad = || "memdump: `memdump SEG:OFF LEN FILE` (SEG hex or DS, OFF hex, LEN 1..4096, FILE of a-z 0-9 _ -, up to 16, not bin or keys)".to_string();
    let [_, addr, len, name] = w else { return Err(bad()) };
    let (seg, off) = addr.split_once(':').ok_or_else(bad)?;
    let seg = if seg == "DS" { None } else { Some(hex(seg).ok_or_else(bad)?) };
    let len = len.parse::<usize>().ok().filter(|n| (1..=4096).contains(n)).ok_or_else(bad)?;
    if name.is_empty() || name.len() > 16 || *name == "bin" || *name == "keys" || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-".contains(&b)) {
        return Err(bad());
    }
    Ok(MemDump { seg, off: hex(off).ok_or_else(bad)?, len, name: name.to_string() })
}

fn num(word: Option<&&str>, lo: f64, hi: f64, what: &str) -> Result<f64, String> {
    let v: f64 = word.and_then(|w| w.parse().ok()).ok_or(format!("{what}: number expected"))?;
    if v.is_finite() && (lo..=hi).contains(&v) { Ok(v) } else { Err(format!("{what}: {v} outside {lo}..{hi}")) }
}

fn key_ok(k: &str) -> bool {
    let fkey = k.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=12).contains(&n));
    fkey || matches!(k, "enter" | "esc" | "space" | "tab" | "bs" | "up" | "down" | "left" | "right" | "home")
        || (k.len() == 1 && k.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// The word INT 16h AH=00h returns for a key name (scan code * 256 + ASCII, IBM PC BIOS, US layout); `None` for a key that
/// AH=00h never returns (F11 and F12 are enhanced-keyboard keys, read only by AH=10h).
pub fn key_word(k: &str) -> Option<u16> {
    const ROWS: [(&str, u16); 4] = [("1234567890", 0x02), ("qwertyuiop", 0x10), ("asdfghjkl", 0x1E), ("zxcvbnm", 0x2C)];
    let word = |scan: u16, ascii: u8| Some(scan << 8 | u16::from(ascii));
    match k {
        "enter" => word(0x1C, 0x0D),
        "esc" => word(0x01, 0x1B),
        "space" => word(0x39, b' '),
        "tab" => word(0x0F, 0x09),
        "bs" => word(0x0E, 0x08),
        "up" => word(0x48, 0),
        "down" => word(0x50, 0),
        "left" => word(0x4B, 0),
        "right" => word(0x4D, 0),
        "home" => word(0x47, 0),
        // an uppercase letter is the shifted word: its key's scan code with the uppercase ASCII (`A` = 1E41h)
        _ if k.len() == 1 => ROWS.iter().find_map(|(row, first)| row.find(&k.to_ascii_lowercase()).map(|i| word(first + i as u16, k.as_bytes()[0])))?,
        _ => match k.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()) {
            Some(n @ 1..=10) => word(0x3A + n, 0),
            _ => None,
        },
    }
}

pub fn parse(text: &str) -> Result<Script, String> {
    let (mut seed, mut wait, mut pace, mut keys, mut dump, mut fin) = (None, None, None, None, None, None);
    let (mut clock, mut mems, mut feed) = (false, vec![], false);
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("");
        let w: Vec<&str> = line.split_whitespace().collect();
        let Some(&dir) = w.first() else { continue };
        let at = |e: String| format!("line {}: {e}", n + 1);
        let dup = |name: &str| format!("line {}: {name} given twice", n + 1);
        match dir {
            "seed" if seed.is_none() => {
                seed = Some(match w.get(1) {
                    Some(&"none") => None,
                    Some(h) if h.len() == 8 && h.bytes().all(|b| b.is_ascii_hexdigit()) => {
                        let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap();
                        Some([b(0), b(2), b(4), b(6)]) // the bytes in the order given, as `SM` takes them
                    }
                    _ => return Err(at("seed: 8 hex digits or none".into())),
                })
            }
            "wait" if wait.is_none() => wait = Some(num(w.get(1), 0.0, 60.0, "wait").map_err(at)?),
            "pace" if pace.is_none() => pace = Some(num(w.get(1), 0.5, 10.0, "pace").map_err(at)?),
            "clock" if !clock => {
                if w.get(1) != Some(&"vclock") {
                    return Err(at("clock: only `vclock` exists".into()));
                }
                clock = true;
            }
            "keys" if keys.is_none() => {
                let k: Vec<String> = w[1..].iter().map(|s| s.to_string()).collect();
                if k.is_empty() || !k.iter().all(|s| key_ok(s)) {
                    return Err(at("keys: unknown key name".into()));
                }
                keys = Some(k);
            }
            "dump" if dump.is_none() => {
                if w.len() != 7 || w[1] != "start" || w[3] != "every" || w[5] != "count" {
                    return Err(at("dump: `dump start S every E count C`".into()));
                }
                let s = num(w.get(2), 0.0, 3600.0, "start").map_err(at)?;
                let e = num(w.get(4), 1.0, 3600.0, "every").map_err(at)?;
                let c = num(w.get(6), 1.0, 500.0, "count").map_err(at)?;
                dump = Some((s, e, c as u32));
            }
            "final" if fin.is_none() => match w.as_slice() {
                [_, p] if p.split('/').all(|c| !c.is_empty() && c != ".." && c != "." && c.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))) => fin = Some(p.to_string()),
                _ => return Err(at("final: one relative path of A-Z a-z 0-9 . _ - and /".into())),
            },
            "memdump" => mems.push(memdump(&w).map_err(at)?),
            "feed" if !feed => {
                if w.len() != 1 {
                    return Err(at("feed: no arguments".into()));
                }
                feed = true;
            }
            "seed" | "wait" | "pace" | "clock" | "keys" | "dump" | "final" | "feed" => return Err(dup(dir)),
            _ => return Err(at(format!("unknown directive `{dir}`"))),
        }
    }
    if !clock {
        return Err("`clock vclock` is required (the stand always loads VCLOCK.COM)".into());
    }
    let seed = seed.ok_or("`seed` is required (8 hex digits or none)")?;
    let keys = keys.ok_or("`keys` is required")?;
    let (dump_start, dump_every, dump_count) = if feed {
        if wait.is_some() || pace.is_some() || dump.is_some() {
            return Err("feed: `wait`, `pace` and `dump` belong to typed runs (a feed run dumps at every key read)".into());
        }
        if seed.is_none() {
            return Err("feed: needs a seed (Crt's segment is read at the first Randomize stop)".into());
        }
        if let Some(k) = keys.iter().find(|k| key_word(k).is_none()) {
            return Err(format!("feed: `{k}` is not a key INT 16h AH=00h returns"));
        }
        (0.0, 0.0, keys.len() as u32 + 1)
    } else {
        if let Some(k) = keys.iter().find(|k| *k == "home" || k.bytes().any(|b| b.is_ascii_uppercase())) {
            return Err(format!("keys: `{k}` needs `feed` (AUTOTYPE is not known to type it)"));
        }
        dump.ok_or("`dump` is required")?
    };
    if seed.is_none() && mems.iter().any(|m| m.seg.is_none()) {
        return Err("memdump DS: needs a seed (DS is read at the first Randomize stop)".into());
    }
    Ok(Script {
        seed,
        wait: wait.unwrap_or(5.0),
        pace: pace.unwrap_or(10.0),
        keys,
        dump_start,
        dump_every,
        dump_count,
        final_screen: fin,
        memdumps: mems,
        feed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const OK: &str = "seed 78563412 # c\nclock vclock\nwait 5\npace 7.0\nkeys enter 2 f1\ndump start 18 every 6 count 3\n";

    #[test]
    fn parses_the_documented_example() {
        let s = parse(OK).unwrap();
        assert_eq!(s.seed, Some([0x78, 0x56, 0x34, 0x12]));
        assert_eq!((s.pace, s.keys.len(), s.dump_count), (7.0, 3, 3));
    }

    #[test]
    fn rejects_what_could_reach_the_conf_or_break_it() {
        for bad in [
            "keys enter\nkeys a", "keys a;b", "keys enter\nrm", "pace 11", "wait -1", "seed 1234",
            "seed 1234567g", "clock real", "final ../x", "final /etc/passwd", "final a b", "dump start 1 every 0 count 2", "keys a\nnl\u{0}",
        ] {
            let t = OK.lines().filter(|l| !bad.lines().any(|b| l.starts_with(b.split(' ').next().unwrap()))).collect::<Vec<_>>().join("\n");
            assert!(parse(&format!("{t}\n{bad}")).is_err(), "accepted {bad:?}");
        }
        assert!(parse("seed none\nclock vclock\nkeys a").is_err(), "dump is required");
    }

    #[test]
    fn memdump_parses_and_rejects_a_malformed_directive() {
        let s = parse(&format!("{OK}memdump DS:44DA 6 bc\nmemdump 1CE8:0010 4 x-1\n")).unwrap();
        assert_eq!(s.memdumps[0], MemDump { seg: None, off: 0x44DA, len: 6, name: "bc".into() });
        assert_eq!(s.memdumps[1].seg, Some(0x1CE8));
        for bad in [
            "memdump", "memdump DS:44DA 6", "memdump DS:44DA 6 bc x", "memdump 44DA 6 bc", "memdump DS:1234\x35 6 bc", "memdump ES:10 6 bc",
            "memdump DS:44DA 0 bc", "memdump DS:44DA 4097 bc", "memdump DS:44DA -1 bc", "memdump DS:44DA 6 BC", "memdump DS:44DA 6 a/b",
            "memdump DS:44DA 6 abcdefghijklmnopq", "memdump DS:xyz 6 bc", "memdump DS:44DA 6 bin", "memdump DS:44DA 6 keys",
        ] {
            assert!(parse(&format!("{OK}{bad}\n")).is_err(), "accepted {bad:?}");
        }
        assert!(parse(&OK.replace("seed 78563412", "seed none").replace("# c", "")).is_ok());
        assert!(parse(&format!("{}memdump DS:44DA 6 bc\n", OK.replace("seed 78563412", "seed none"))).is_err(), "DS needs a seed");
    }

    const FEED: &str = "seed 78563412\nclock vclock\nfeed\nkeys enter 2 home space f10 z\nmemdump DS:44DA 6 bc\n";

    #[test]
    fn a_feed_script_dumps_at_every_key_and_refuses_what_only_typing_uses() {
        let s = parse(FEED).unwrap();
        assert!(s.feed && !parse(OK).unwrap().feed);
        assert_eq!((s.keys.len(), s.dump_count), (6, 7), "dumps 0 to 6: one before each key read, the last after all keys");
        for (bad, why) in [
            ("feed\nfeed", "given twice"), ("feed x", "no arguments"), ("feed\nwait 5", "typed runs"), ("feed\npace 10", "typed runs"),
            ("feed\ndump start 1 every 1 count 1", "typed runs"), ("feed\nkeys f11", "AH=00h"), ("feed\nkeys f12", "AH=00h"),
        ] {
            // the feed script without its `feed` line (and without its keys when the case gives its own), then the case
            let t = FEED.lines().filter(|l| *l != "feed" && !(bad.contains("keys") && l.starts_with("keys"))).collect::<Vec<_>>().join("\n");
            let e = parse(&format!("{t}\n{bad}\n")).unwrap_err();
            assert!(e.contains(why), "{bad:?}: {e}");
        }
        assert!(parse(&FEED.replace("seed 78563412", "seed none").replace("memdump DS:44DA 6 bc\n", "")).unwrap_err().contains("needs a seed"));
        assert!(parse(&OK.replace("keys enter 2 f1", "keys home")).unwrap_err().contains("needs `feed`"));
        assert_eq!(parse(&FEED.replace(" z\n", " A z\n")).unwrap().keys.last().map(String::as_str), Some("z"), "a feed script takes `A`");
        assert!(parse(&OK.replace("keys enter 2 f1", "keys A")).unwrap_err().contains("needs `feed`"));
    }

    #[test]
    fn key_words_are_the_bios_scan_and_ascii_pairs() {
        let words: Vec<u16> = ["enter", "esc", "space", "tab", "bs", "up", "down", "left", "right", "home", "f1", "f10", "1", "9", "0", "q", "p", "a", "l", "z", "m"]
            .iter()
            .map(|k| key_word(k).unwrap())
            .collect();
        assert_eq!(
            words,
            [0x1C0D, 0x011B, 0x3920, 0x0F09, 0x0E08, 0x4800, 0x5000, 0x4B00, 0x4D00, 0x4700, 0x3B00, 0x4400, 0x0231, 0x0A39, 0x0B30, 0x1071, 0x1970, 0x1E61, 0x266C, 0x2C7A, 0x326D]
        );
        assert_eq!((key_word("f11"), key_word("f12"), key_word("ab")), (None, None, None));
        // an uppercase letter is the shifted word: the same scan code, the uppercase ASCII (the credits read 41h only)
        let upper: Vec<Option<u16>> = ["A", "Q", "L", "Z", "M"].iter().map(|k| key_word(k)).collect();
        assert_eq!(upper, [Some(0x1E41), Some(0x1051), Some(0x264C), Some(0x2C5A), Some(0x324D)]);
    }
}
