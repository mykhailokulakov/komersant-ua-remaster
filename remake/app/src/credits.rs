use crate::bankruptcy::{message_box, Ports};
use crate::ports::presenter::AUTHOR_BOX_ROWS;
use crate::ports::{wait_for_key, Key, Line, View};

const FIRST_BOTTOM: u8 = 25 + AUTHOR_BOX_ROWS;
const KEY_BOTTOM: u8 = 16;
const STEP_MS: u32 = 100;

pub fn copyright(p: &mut Ports) {
    if message_box(p, Line::msg("str_0000_5a14"), Line::msg("str_0000_5a28")) == Key::Enter {
        show_author_credits(p);
    }
}

fn show_author_credits(p: &mut Ports) {
    for bottom in (KEY_BOTTOM..=FIRST_BOTTOM).rev() {
        p.presenter.show(View::AuthorBox { bottom });
        p.clock.sleep(STEP_MS);
        if bottom == KEY_BOTTOM {
            wait_for_key(p.input);
        }
        p.presenter.show(View::AuthorBoxOff);
    }
}
