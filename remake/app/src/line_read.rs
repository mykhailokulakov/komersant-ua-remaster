use crate::bankruptcy::Ports;
use crate::ports::View;
use core::cmp::Ordering;
use domain::real48::Real48;
use domain::real48_text::{val_long, val_real};

pub(crate) const LINE_MAX: usize = 126;

pub fn read_int_in_range(min: i16, max: i16, p: &mut Ports) -> i16 {
    loop {
        if let Ok(n) = val_long(p.input.read_line(LINE_MAX).as_bytes()) {
            let n = n as i16;
            if (min..=max).contains(&n) {
                return n;
            }
        }
        p.speaker.beep();
        p.presenter.show(View::LineAgain);
    }
}

pub fn read_amount(max: Real48, p: &mut Ports) -> Option<Real48> {
    read_amount_from(Real48::from_regs(0x81, 0, 0), max, p)
}

pub fn read_amount_from(min: Real48, max: Real48, p: &mut Ports) -> Option<Real48> {
    p.input.input_line().esc_cancels = true;
    let amount = loop {
        let line = p.input.read_line(LINE_MAX);
        let x = val_real(line.as_bytes());
        if p.input.input_line().cancelled() || line.is_empty() || x.is_ok_and(|x| x.cmp(Real48::ZERO) == Ordering::Equal) {
            break None;
        }
        if let Ok(x) = x {
            if min.cmp(x) != Ordering::Greater && x.cmp(max) != Ordering::Greater {
                break Some(x);
            }
        }
        p.speaker.beep();
        p.presenter.show(View::LineAgain);
    };
    p.input.input_line().esc_cancels = false;
    amount
}
