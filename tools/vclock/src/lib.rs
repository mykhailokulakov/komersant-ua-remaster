
pub const STEP_HUNDREDTHS: u8 = 37;
pub const DATE: (u16, u8, u8, u8) = (1991, 9, 27, 5);
pub const START: (u8, u8, u8, u8) = (12, 0, 0, 0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub hour: u8,
    pub min: u8,
    pub sec: u8,
    pub hund: u8,
}

impl Time {
    pub fn start() -> Self {
        Time { hour: START.0, min: START.1, sec: START.2, hund: START.3 }
    }
    pub fn on_key(mut self) -> Self {
        self.hund += STEP_HUNDREDTHS;
        if self.hund >= 100 {
            self.hund -= 100;
            self.sec += 1;
            if self.sec >= 60 {
                self.sec -= 60;
                self.min += 1;
                if self.min >= 60 {
                    self.min -= 60;
                    self.hour += 1;
                }
            }
        }
        self
    }
}

const ORG: u16 = 0x100;
pub const FED: u16 = 0x10F;
pub const KEYPRESSED_RET: u16 = 0x0305;
pub const FLUSH_RET: u16 = 0x0945;
pub const FLUSH_CS_BELOW_CRT: u16 = 0x1400 - 0x0DB6;

fn w(v: u16) -> [u8; 2] {
    v.to_le_bytes()
}

fn pos(b: &[u8]) -> u16 {
    ORG + b.len() as u16
}

fn clock_step(b: &mut Vec<u8>, time: u16) {
    let t_min = time + 2;
    b.extend([0x50, 0x52]);
    b.extend([0x2E, 0xA1]);
    b.extend(w(time));
    b.extend([0x2E, 0x8B, 0x16]);
    b.extend(w(t_min));
    b.extend([0x04, STEP_HUNDREDTHS]);
    b.extend([0x3C, 100]);
    let j1 = b.len();
    b.extend([0x72, 0]);
    b.extend([0x2C, 100]);
    b.extend([0xFE, 0xC4]);
    b.extend([0x80, 0xFC, 60]);
    let j2 = b.len();
    b.extend([0x72, 0]);
    b.extend([0x80, 0xEC, 60]);
    b.extend([0xFE, 0xC2]);
    b.extend([0x80, 0xFA, 60]);
    let j3 = b.len();
    b.extend([0x72, 0]);
    b.extend([0x80, 0xEA, 60]);
    b.extend([0xFE, 0xC6]);
    let done = b.len();
    b.extend([0x2E, 0xA3]);
    b.extend(w(time));
    b.extend([0x2E, 0x89, 0x16]);
    b.extend(w(t_min));
    b.extend([0x5A, 0x58]);
    for j in [j1, j2, j3] {
        b[j + 1] = (done - (j + 2)) as u8;
    }
}

fn land(b: &mut [u8], j: usize) {
    b[j + 1] = (b.len() - (j + 2)) as u8;
}

pub fn build(keys: &[u16]) -> Vec<u8> {
    let feed = !keys.is_empty();
    let mut b: Vec<u8> = Vec::new();
    b.extend([0xE9, 0, 0]);
    let old21 = pos(&b);
    b.extend([0, 0, 0, 0]);
    let old16 = pos(&b);
    b.extend([0, 0, 0, 0]);
    let time = pos(&b);
    b.extend([START.3, START.2, START.1, START.0]);
    let t_min = time + 2;
    if feed {
        assert_eq!(pos(&b), FED);
        b.extend([0, 0]);
    }

    let int21 = pos(&b);
    b.extend([0x80, 0xFC, 0x2A]);
    let j_date = b.len();
    b.extend([0x74, 0]);
    b.extend([0x80, 0xFC, 0x2C]);
    let j_time = b.len();
    b.extend([0x74, 0]);
    b.extend([0x2E, 0xFF, 0x2E]);
    b.extend(w(old21));
    land(&mut b, j_date);
    b.extend([0xB9]);
    b.extend(w(DATE.0));
    b.extend([0xBA, DATE.2, DATE.1]);
    b.extend([0xB0, DATE.3]);
    b.push(0xCF);
    land(&mut b, j_time);
    b.extend([0x2E, 0x8B, 0x0E]);
    b.extend(w(t_min));
    b.extend([0x2E, 0x8B, 0x16]);
    b.extend(w(time));
    b.push(0xCF);

    let int16 = pos(&b);
    if !feed {
        b.extend([0x0A, 0xE4]);
        let j_chain = b.len();
        b.extend([0x75, 0]);
        clock_step(&mut b, time);
        land(&mut b, j_chain);
        b.extend([0x2E, 0xFF, 0x2E]);
        b.extend(w(old16));
    } else {
        let n = u16::try_from(keys.len()).expect("too many keys");
        let mut tables = vec![];
        b.extend([0x0A, 0xE4]);
        let j_get = b.len();
        b.extend([0x74, 0]);
        b.extend([0x80, 0xFC, 0x01]);
        let j_peek = b.len();
        b.extend([0x74, 0]);
        b.extend([0x2E, 0xFF, 0x2E]);
        b.extend(w(old16));
        land(&mut b, j_peek);
        b.extend([0x55, 0x8B, 0xEC, 0x53]);
        b.extend([0x81, 0x7E, 0x02]);
        b.extend(w(KEYPRESSED_RET));
        let r1 = b.len();
        b.extend([0x75, 0]);
        b.extend([0x81, 0x7E, 0x08]);
        b.extend(w(FLUSH_RET));
        let r2 = b.len();
        b.extend([0x75, 0]);
        b.extend([0x8B, 0x5E, 0x04]);
        b.extend([0x81, 0xEB]);
        b.extend(w(FLUSH_CS_BELOW_CRT));
        b.extend([0x3B, 0x5E, 0x0A]);
        let r3 = b.len();
        b.extend([0x75, 0]);
        b.extend([0x5B, 0x5D, 0xFB, 0xCA, 0x02, 0x00]);
        for j in [r1, r2, r3] {
            land(&mut b, j);
        }
        b.extend([0x2E, 0x8B, 0x1E]);
        b.extend(w(FED));
        b.extend([0xD1, 0xE3]);
        b.extend([0x2E, 0x8B, 0x87]);
        tables.push(b.len());
        b.extend([0, 0]);
        b.extend([0x5B, 0x5D, 0x0B, 0xE4, 0xFB, 0xCA, 0x02, 0x00]);
        land(&mut b, j_get);
        b.push(0x53);
        b.extend([0x2E, 0x8B, 0x1E]);
        b.extend(w(FED));
        b.extend([0x81, 0xFB]);
        b.extend(w(n));
        b.extend([0x72, 0x03]);
        b.extend([0xFB, 0xEB, 0xFE]);
        b.extend([0x2E, 0xFF, 0x06]);
        b.extend(w(FED));
        b.extend([0xD1, 0xE3]);
        b.extend([0x2E, 0x8B, 0x87]);
        tables.push(b.len());
        b.extend([0, 0]);
        b.push(0x5B);
        clock_step(&mut b, time);
        b.push(0xCF);
        let table = pos(&b);
        for t in tables {
            b[t..t + 2].copy_from_slice(&w(table));
        }
        for k in keys {
            b.extend(w(*k));
        }
        b.extend([0, 0]);
    }

    let init = pos(&b);
    for (n, old, new) in [(0x21u8, old21, int21), (0x16, old16, int16)] {
        b.extend([0xB8, n, 0x35, 0xCD, 0x21]);
        b.extend([0x89, 0x1E]);
        b.extend(w(old));
        b.extend([0x8C, 0x06]);
        b.extend(w(old + 2));
        b.push(0xBA);
        b.extend(w(new));
        b.extend([0xB8, n, 0x25, 0xCD, 0x21]);
    }
    b.push(0xBA);
    b.extend(w((init + 15) >> 4));
    b.extend([0xB8, 0x00, 0x31, 0xCD, 0x21]);
    let rel = init - (ORG + 3);
    b[1..3].copy_from_slice(&w(rel));
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEYLESS: &str = "e96c0000000000000000000000000c80fc2a740a80fc2c740e2eff2e0301b9c707ba1b09b005cf2e8b0e0d012e8b160b01cf0ae4753450522ea10b012e8b160d0104253c6472182c64fec480fc3c720f80ec3cfec280fa3c720580ea3cfec62ea30b012e89160d015a582eff2e0701b82135cd21891e03018c060501ba0f01b82125cd21b81635cd21891e07018c060901ba3201b81625cd21ba1700b80031cd21";

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn the_keyless_build_is_the_recorded_com_byte_for_byte() {
        let b = build(&[]);
        assert_eq!(hex(&b), KEYLESS);
        assert_eq!(
            hex(&b[0x32..0x6F]),
            concat!("0ae47534", "50522ea10b012e8b160d0104253c6472182c64fec480fc3c720f80ec3cfec280fa3c720580ea3cfec6",
                "2ea30b012e89160d015a58", "2eff2e0701")
        );
    }

    #[test]
    fn the_feed_handler_is_asserted_whole() {
        let b = build(&[0x1C0D, 0x3920]);
        assert_eq!(FED, 0x10F);
        assert_eq!(&b[0x0B..0x11], &[0, 0, 0, 12, 0, 0]);
        let h = concat!(
            "0ae47442", "80fc017405", "2eff2e0701",
            "558bec53", "817e0205037519", "817e0845097512", "8b5e04", "81eb4a06", "3b5e0a", "7506",
            "5b5dfbca0200",
            "2e8b1e0f01d1e32e8b87cb01", "5b5d0be4fbca0200",
            "532e8b1e0f0181fb02007203", "fbebfe", "2eff060f01d1e32e8b87cb015b",
            "50522ea10b012e8b160d0104253c6472182c64fec480fc3c720f80ec3cfec280fa3c720580ea3cfec62ea30b012e89160d015a58cf",
            "0d1c20390000",
        );
        assert_eq!(hex(&b[0x34..0xD1]), h);
        assert_eq!(&b[0x50..0x52], &w(FLUSH_RET));
        assert_eq!(hex(&b[b.len() - 8..]), "ba1e00b80031cd21");
    }

    #[test]
    fn clock_sequence_is_deterministic_and_carries() {
        let run = |n: usize| (0..n).fold(Time::start(), |t, _| t.on_key());
        assert_eq!(run(0), Time { hour: 12, min: 0, sec: 0, hund: 0 });
        assert_eq!(run(3), Time { hour: 12, min: 0, sec: 1, hund: 11 });
        assert_eq!(run(100), run(100));
        assert_eq!(run(100), Time { hour: 12, min: 0, sec: 37, hund: 0 });
        assert_eq!(run(10000), Time { hour: 13, min: 1, sec: 40, hund: 0 });
    }
}
