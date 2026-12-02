//! The pause screen, `MAIN.proc_57B9` (0000:57B9), which the main loop calls on F10 or 0 (`spec/turn-calendar.md` rules 24, 25;
//! R36). No day passes while it is up. Its decoration comes from the presenter's own generator, never from `RandomSource`
//! (`spec/departures.md`, Pause screen draws: F11 (b)).
use crate::bankruptcy::Ports;
use crate::main_screen::{GameState, KEY_SLICE_MS};
use crate::ports::View;

/// Rule 24: the screen saved, the seconds counted through the clock until a key, the key dropped, the counted seconds added to
/// `play_time_origin`, the screen put back. `last_tick_second` is left at the last second seen (rule 25).
pub fn pause(g: &mut GameState, p: &mut Ports) {
    p.presenter.show(View::PauseBegin); // orig: 0000:57C8-5808, 0000:5818-5846
    let c = &mut g.calendar;
    c.last_tick_second = 0; // orig: 0000:580F
    let mut secs: u16 = 0; // a Word, orig: 0000:5812
    loop {
        let second = u16::from(p.clock.now().second); // orig: 0000:585D
        if second != c.last_tick_second {
            c.last_tick_second = second; // orig: 0000:586E
            secs = secs.wrapping_add(1); // orig: 0000:5871
        }
        p.presenter.show(View::Pause { secs }); // orig: 0000:5875-5995
        if p.input.next_key(KEY_SLICE_MS).is_some() {
            break; // the key is read and dropped, orig: 0000:599A-59AB
        }
    }
    c.play_time_origin += i32::from(secs); // orig: 0000:59AE-59BF
    p.presenter.show(View::PauseEnd); // orig: 0000:59C3-5A10
}
