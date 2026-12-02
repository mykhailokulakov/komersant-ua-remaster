//! The range readers of U0DB6 that the visits share, `ReadRealInRange` and `ReadIntInRange`: a line entry (`PlayerInput::read_line`) parsed and checked, with a `Beep`
//! and a fresh entry from the point the read saved (`View::LineAgain`) for every line refused.
use crate::bankruptcy::Ports;
use crate::ports::{SoundCue, View};
use core::cmp::Ordering;
use domain::real48::Real48;
use domain::real48_text::{val_long, val_real};

/// Crt's input line holds at most 126 characters (1400:03D8).
pub(crate) const LINE_MAX: usize = 126;

/// `ReadRealInRange(min, max)` (0DB6:02D8): lines that `Val` refuses (`ReadReal` 0DB6:0234, with F-6) or that are out of range
/// are refused with a `Beep`. A non-ASCII character is never a digit, so its bytes are refused as CP866's would be. After each
/// `Beep` the entry starts again at the point saved when the read began, with the rest of that row cleared (`View::LineAgain`,
/// KOM-152, KOM-158); nothing left of the point is drawn again.
pub fn read_real_in_range(min: Real48, max: Real48, p: &mut Ports) -> Real48 {
    loop {
        if let Ok(x) = val_real(p.input.read_line(LINE_MAX).as_bytes()) {
            if min.cmp(x) != Ordering::Greater && x.cmp(max) != Ordering::Greater {
                return x; // orig: 0DB6:0303-0DB6:0333
            }
        }
        p.presenter.cue(SoundCue::Beep); // orig: 0DB6:02AC, 0DB6:0336
        p.presenter.show(View::LineAgain); // orig: 0DB6:025F-0264 (loop back at 0DB6:02B4), 0DB6:0341-0346
    }
}

/// `ReadIntInRange(min, max)` (0DB6:00E9): `ReadInt` keeps the low word of `ValLong`'s Longint (0DB6:00C5), which is compared
/// signed (0DB6:0114, 0DB6:011C), so `65537` reads as 1 (R18). A refused line is read again as in `read_real_in_range`.
pub fn read_int_in_range(min: i16, max: i16, p: &mut Ports) -> i16 {
    loop {
        if let Ok(n) = val_long(p.input.read_line(LINE_MAX).as_bytes()) {
            let n = n as i16;
            if (min..=max).contains(&n) {
                return n; // orig: 0DB6:0114-011C
            }
        }
        p.presenter.cue(SoundCue::Beep); // orig: 0DB6:00D1, 0DB6:011F
        p.presenter.show(View::LineAgain); // orig: 0DB6:008C-0091 (loop back at 0DB6:00D9), 0DB6:012A-012F
    }
}

/// The exchange's and the property screen's amount (`spec/exchange.md` rules 6, 10, 17 and 19): `ReadRealInRange(1.0, max)`,
/// except that Esc, an empty line or 0 cancels and gives `None` (R69, `spec/departures.md`), where the original refuses them.
pub fn read_amount(max: Real48, p: &mut Ports) -> Option<Real48> {
    p.input.input_line().esc_cancels = true;
    let amount = loop {
        let line = p.input.read_line(LINE_MAX);
        let x = val_real(line.as_bytes());
        if p.input.input_line().cancelled() || line.is_empty() || x.is_ok_and(|x| x.cmp(Real48::ZERO) == Ordering::Equal) {
            break None;
        }
        if let Ok(x) = x {
            if Real48::from_regs(0x81, 0, 0).cmp(x) != Ordering::Greater && x.cmp(max) != Ordering::Greater {
                break Some(x); // 1.0, orig: 0DB6:0303-0DB6:0333
            }
        }
        p.presenter.cue(SoundCue::Beep); // orig: 0DB6:0336
        p.presenter.show(View::LineAgain); // orig: 0DB6:0341-0346
    };
    p.input.input_line().esc_cancels = false;
    amount
}
