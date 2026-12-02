//! VCLOCK.COM: a DOS resident program that answers INT 21h AH=2Ah (GetDate) and AH=2Ch (GetTime)
//! from a virtual clock, so a run of the original game sees the same times every time.
//!
//! The clock advances only when the program reads a key (INT 16h AH=00h), by `STEP_HUNDREDTHS`.
//! Why: GetTime runs once per pass of the game's key-wait loop (F13), so a clock that advanced per call
//! would depend on how many passes ran before a key arrived, that is, on the host's typing pace.
//! Tying the clock to keys read removes that dependence; the cost is that nothing may wait for the
//! clock to change while no key is read, and the game's day tick passes a day only when the second
//! changes, so no game day passes while the player is idle.
//! No assembler is installed (R5.2), so the machine code is written as bytes here and checked with
//! `tools/disasm.py`.

/// Hundredths of a second added to the virtual time for each key read.
pub const STEP_HUNDREDTHS: u8 = 37;
/// Virtual date: 1991-09-27, a Friday (weekday 5).
pub const DATE: (u16, u8, u8, u8) = (1991, 9, 27, 5);
/// Virtual start time: hour, minute, second, hundredths.
pub const START: (u8, u8, u8, u8) = (12, 0, 0, 0);

/// Virtual time as the program keeps it.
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
    /// What one key read does to the clock; the code in `build` does the same.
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
/// Offset of `fed`, the count of keys handed out, in a feed build (the word after the time).
pub const FED: u16 = 0x10F;
/// The return IP of `Crt.KeyPressed`'s `int 16h` (1400:0303), on the stack when the feed's AH=01h runs.
pub const KEYPRESSED_RET: u16 = 0x0305;
/// The return IP of the `MessageBox` flush's `lcall Crt.KeyPressed` at 0DB6:0940 (lin 0E4A0).
pub const FLUSH_RET: u16 = 0x0945;
/// Crt's segment minus the flush's (1400 - 0DB6): the flush's CS seen from KeyPressed's own CS.
pub const FLUSH_CS_BELOW_CRT: u16 = 0x1400 - 0x0DB6;

fn w(v: u16) -> [u8; 2] {
    v.to_le_bytes()
}

fn pos(b: &[u8]) -> u16 {
    ORG + b.len() as u16
}

/// Adds STEP_HUNDREDTHS to the time at `time`: push ax/dx ... pop dx/ax, so AX and DX survive.
fn clock_step(b: &mut Vec<u8>, time: u16) {
    let t_min = time + 2;
    b.extend([0x50, 0x52]); // push ax / push dx
    b.extend([0x2E, 0xA1]); // mov ax,cs:[hund,sec]
    b.extend(w(time));
    b.extend([0x2E, 0x8B, 0x16]); // mov dx,cs:[min,hour]
    b.extend(w(t_min));
    b.extend([0x04, STEP_HUNDREDTHS]); // add al,step
    b.extend([0x3C, 100]); // cmp al,100
    let j1 = b.len();
    b.extend([0x72, 0]); // jb done
    b.extend([0x2C, 100]); // sub al,100
    b.extend([0xFE, 0xC4]); // inc ah
    b.extend([0x80, 0xFC, 60]); // cmp ah,60
    let j2 = b.len();
    b.extend([0x72, 0]); // jb done
    b.extend([0x80, 0xEC, 60]); // sub ah,60
    b.extend([0xFE, 0xC2]); // inc dl
    b.extend([0x80, 0xFA, 60]); // cmp dl,60
    let j3 = b.len();
    b.extend([0x72, 0]); // jb done
    b.extend([0x80, 0xEA, 60]); // sub dl,60
    b.extend([0xFE, 0xC6]); // inc dh
    let done = b.len();
    b.extend([0x2E, 0xA3]); // mov cs:[hund,sec],ax
    b.extend(w(time));
    b.extend([0x2E, 0x89, 0x16]); // mov cs:[min,hour],dx
    b.extend(w(t_min));
    b.extend([0x5A, 0x58]); // pop dx / pop ax
    for j in [j1, j2, j3] {
        b[j + 1] = (done - (j + 2)) as u8;
    }
}

/// Points the short jump at `j` to the current end of `b`.
fn land(b: &mut [u8], j: usize) {
    b[j + 1] = (b.len() - (j + 2)) as u8;
}

/// Builds the COM file. Layout: jmp init, the data words, the INT 21h and INT 16h handlers, (feed: the key table), init.
/// With no keys the INT 16h handler steps the clock on AH=00h and chains to the BIOS (the build of every M2 recording).
/// With keys it is the feed (R38 item 4): AH=00h hands out the next key word, AH=01h answers "ready" except at the
/// `MessageBox` flush, and a read past the last key parks the machine.
pub fn build(keys: &[u16]) -> Vec<u8> {
    let feed = !keys.is_empty();
    let mut b: Vec<u8> = Vec::new();
    b.extend([0xE9, 0, 0]); // jmp init, patched below
    let old21 = pos(&b);
    b.extend([0, 0, 0, 0]);
    let old16 = pos(&b);
    b.extend([0, 0, 0, 0]);
    let time = pos(&b); // hund, sec, min, hour
    b.extend([START.3, START.2, START.1, START.0]);
    let t_min = time + 2;
    if feed {
        assert_eq!(pos(&b), FED);
        b.extend([0, 0]); // fed
    }

    // INT 21h handler
    let int21 = pos(&b);
    b.extend([0x80, 0xFC, 0x2A]); // cmp ah,2Ah
    let j_date = b.len();
    b.extend([0x74, 0]); // je getdate
    b.extend([0x80, 0xFC, 0x2C]); // cmp ah,2Ch
    let j_time = b.len();
    b.extend([0x74, 0]); // je gettime
    b.extend([0x2E, 0xFF, 0x2E]); // jmp far cs:[old21]
    b.extend(w(old21));
    land(&mut b, j_date);
    b.extend([0xB9]); // mov cx,year
    b.extend(w(DATE.0));
    b.extend([0xBA, DATE.2, DATE.1]); // mov dx,month:day (dh,dl)
    b.extend([0xB0, DATE.3]); // mov al,weekday
    b.push(0xCF); // iret
    land(&mut b, j_time);
    b.extend([0x2E, 0x8B, 0x0E]); // mov cx,cs:[min,hour]
    b.extend(w(t_min));
    b.extend([0x2E, 0x8B, 0x16]); // mov dx,cs:[hund,sec]
    b.extend(w(time));
    b.push(0xCF); // iret

    let int16 = pos(&b);
    if !feed {
        // INT 16h handler: on AH=00h advance the clock, then chain
        b.extend([0x0A, 0xE4]); // or ah,ah
        let j_chain = b.len();
        b.extend([0x75, 0]); // jnz chain
        clock_step(&mut b, time);
        land(&mut b, j_chain);
        b.extend([0x2E, 0xFF, 0x2E]); // jmp far cs:[old16]
        b.extend(w(old16));
    } else {
        let n = u16::try_from(keys.len()).expect("too many keys");
        let mut tables = vec![]; // offsets of the key-table address, patched once the table is placed
        b.extend([0x0A, 0xE4]); // or ah,ah
        let j_get = b.len();
        b.extend([0x74, 0]); // jz get
        b.extend([0x80, 0xFC, 0x01]); // cmp ah,1
        let j_peek = b.len();
        b.extend([0x74, 0]); // jz peek
        b.extend([0x2E, 0xFF, 0x2E]); // jmp far cs:[old16]
        b.extend(w(old16));
        // peek: [bp+2] the IP after Crt.KeyPressed's int, [bp+4] Crt's CS, [bp+8]/[bp+10] KeyPressed's caller
        land(&mut b, j_peek);
        b.extend([0x55, 0x8B, 0xEC, 0x53]); // push bp / mov bp,sp / push bx
        b.extend([0x81, 0x7E, 0x02]); // cmp word [bp+2],KEYPRESSED_RET
        b.extend(w(KEYPRESSED_RET));
        let r1 = b.len();
        b.extend([0x75, 0]); // jne ready
        b.extend([0x81, 0x7E, 0x08]); // cmp word [bp+8],FLUSH_RET
        b.extend(w(FLUSH_RET));
        let r2 = b.len();
        b.extend([0x75, 0]); // jne ready
        b.extend([0x8B, 0x5E, 0x04]); // mov bx,[bp+4]
        b.extend([0x81, 0xEB]); // sub bx,FLUSH_CS_BELOW_CRT
        b.extend(w(FLUSH_CS_BELOW_CRT));
        b.extend([0x3B, 0x5E, 0x0A]); // cmp bx,[bp+10]
        let r3 = b.len();
        b.extend([0x75, 0]); // jne ready
        // the flush: "none", ZF=1 from the cmp (pop and sti keep it)
        b.extend([0x5B, 0x5D, 0xFB, 0xCA, 0x02, 0x00]); // pop bx / pop bp / sti / retf 2
        for j in [r1, r2, r3] {
            land(&mut b, j);
        }
        // ready: AX := the next key word (0 past the last), ZF=0
        b.extend([0x2E, 0x8B, 0x1E]); // mov bx,cs:[fed]
        b.extend(w(FED));
        b.extend([0xD1, 0xE3]); // shl bx,1
        b.extend([0x2E, 0x8B, 0x87]); // mov ax,cs:[bx+table]
        tables.push(b.len());
        b.extend([0, 0]);
        b.extend([0x5B, 0x5D, 0x0B, 0xE4, 0xFB, 0xCA, 0x02, 0x00]); // pop bx / pop bp / or sp,sp / sti / retf 2
        // get: hand out key `fed`, count it, step the clock
        land(&mut b, j_get);
        b.push(0x53); // push bx
        b.extend([0x2E, 0x8B, 0x1E]); // mov bx,cs:[fed]
        b.extend(w(FED));
        b.extend([0x81, 0xFB]); // cmp bx,n
        b.extend(w(n));
        b.extend([0x72, 0x03]); // jb have
        b.extend([0xFB, 0xEB, 0xFE]); // park: sti / jmp $ (a read past the last key)
        b.extend([0x2E, 0xFF, 0x06]); // have: inc word cs:[fed]
        b.extend(w(FED));
        b.extend([0xD1, 0xE3]); // shl bx,1
        b.extend([0x2E, 0x8B, 0x87]); // mov ax,cs:[bx+table]
        tables.push(b.len());
        b.extend([0, 0]);
        b.push(0x5B); // pop bx
        clock_step(&mut b, time);
        b.push(0xCF); // iret
        let table = pos(&b);
        for t in tables {
            b[t..t + 2].copy_from_slice(&w(table));
        }
        for k in keys {
            b.extend(w(*k));
        }
        b.extend([0, 0]);
    }

    // init: save the old vectors, set ours, stay resident
    let init = pos(&b);
    for (n, old, new) in [(0x21u8, old21, int21), (0x16, old16, int16)] {
        b.extend([0xB8, n, 0x35, 0xCD, 0x21]); // mov ax,35nn / int 21h
        b.extend([0x89, 0x1E]); // mov [old],bx
        b.extend(w(old));
        b.extend([0x8C, 0x06]); // mov [old+2],es
        b.extend(w(old + 2));
        b.push(0xBA); // mov dx,new
        b.extend(w(new));
        b.extend([0xB8, n, 0x25, 0xCD, 0x21]); // mov ax,25nn / int 21h
    }
    b.push(0xBA); // mov dx,paragraphs to keep
    b.extend(w((init + 15) >> 4));
    b.extend([0xB8, 0x00, 0x31, 0xCD, 0x21]); // mov ax,3100h / int 21h
    let rel = init - (ORG + 3);
    b[1..3].copy_from_slice(&w(rel));
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole COM of every M2 recording (meta.txt: VCLOCK.COM sha256 1c052f64...5f01, 161 bytes): the keyless build may
    /// not change a byte, so those runs stay reproducible.
    const KEYLESS: &str = "e96c0000000000000000000000000c80fc2a740a80fc2c740e2eff2e0301b9c707ba1b09b005cf2e8b0e0d012e8b160b01cf0ae4753450522ea10b012e8b160d0104253c6472182c64fec480fc3c720f80ec3cfec280fa3c720580ea3cfec62ea30b012e89160d015a582eff2e0701b82135cd21891e03018c060501ba0f01b82125cd21b81635cd21891e07018c060901ba3201b81625cd21ba1700b80031cd21";

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn the_keyless_build_is_the_recorded_com_byte_for_byte() {
        let b = build(&[]);
        assert_eq!(hex(&b), KEYLESS);
        // its INT 16h handler (KOM-62): or ah,ah / jnz chain / the clock step / jmp far cs:[old16]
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
        assert_eq!(&b[0x0B..0x11], &[0, 0, 0, 12, 0, 0]); // time 12:00:00.00, then fed = 0
        let h = concat!(
            "0ae47442", "80fc017405", "2eff2e0701", // or ah,ah / jz get / cmp ah,1 / jz peek / jmp far cs:[old16]
            // peek: the flush is [bp+2] = 0305 (Crt.KeyPressed's int at 1400:0303), [bp+8] = 0945 and [bp+10] = [bp+4] - 064A
            "558bec53", "817e0205037519", "817e0845097512", "8b5e04", "81eb4a06", "3b5e0a", "7506",
            "5b5dfbca0200", // none: pop bx / pop bp / sti / retf 2 with ZF=1
            "2e8b1e0f01d1e32e8b87cb01", "5b5d0be4fbca0200", // ready: AX = table[fed], ZF=0
            // get: past the last key park (sti / jmp $), else fed += 1, AX = table[fed], the clock step, iret
            "532e8b1e0f0181fb02007203", "fbebfe", "2eff060f01d1e32e8b87cb015b",
            "50522ea10b012e8b160d0104253c6472182c64fec480fc3c720f80ec3cfec280fa3c720580ea3cfec62ea30b012e89160d015a58cf",
            "0d1c20390000", // the key table at 01CB: enter, space, the 0 sentinel
        );
        assert_eq!(hex(&b[0x34..0xD1]), h);
        assert_eq!(&b[0x50..0x52], &w(FLUSH_RET)); // cmp word [bp+8],0945 at 014D
        // init sets INT 16h to 0134 and keeps the table resident: (init 01D1 + 15) >> 4 = 1Eh paragraphs
        assert_eq!(hex(&b[b.len() - 8..]), "ba1e00b80031cd21");
    }

    #[test]
    fn clock_sequence_is_deterministic_and_carries() {
        let run = |n: usize| (0..n).fold(Time::start(), |t, _| t.on_key());
        assert_eq!(run(0), Time { hour: 12, min: 0, sec: 0, hund: 0 });
        assert_eq!(run(3), Time { hour: 12, min: 0, sec: 1, hund: 11 });
        assert_eq!(run(100), run(100));
        // 100 keys * 37 hundredths = 37 seconds
        assert_eq!(run(100), Time { hour: 12, min: 0, sec: 37, hund: 0 });
        // 10000 keys = 3700 seconds = 61 min 40 s
        assert_eq!(run(10000), Time { hour: 13, min: 1, sec: 40, hund: 0 });
    }
}
