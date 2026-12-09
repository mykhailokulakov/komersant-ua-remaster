use crate::bankruptcy::Ports;
use crate::main_screen::{GameState, KEY_SLICE_MS};
use crate::ports::View;

pub fn pause(g: &mut GameState, p: &mut Ports) {
    p.presenter.show(View::PauseBegin);
    let c = &mut g.calendar;
    c.last_tick_second = 0;
    let mut secs: u16 = 0;
    loop {
        let second = u16::from(p.clock.now().second);
        if second != c.last_tick_second {
            c.last_tick_second = second;
            secs = secs.wrapping_add(1);
        }
        p.presenter.show(View::Pause { secs });
        if p.input.next_key(KEY_SLICE_MS).is_some() {
            break;
        }
    }
    c.play_time_origin += i32::from(secs);
    p.presenter.show(View::PauseEnd);
}
