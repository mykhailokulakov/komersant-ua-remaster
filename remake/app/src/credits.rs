//! The authors' credits on the main screen's `A` (`spec/intro-credits.md` rules 13 to 15): the copyright box, and on its Enter
//! `ShowAuthorCredits` (0DB6:57AE), the author box rising one row per `Delay(100)`. No day passes and nothing is drawn from the
//! game's random stream.
use crate::bankruptcy::{message_box, Ports};
use crate::ports::presenter::AUTHOR_BOX_ROWS;
use crate::ports::{wait_for_key, Key, Line, View};

/// The box's bottom (shadow) row at the first step and at the key wait; the loop ends at 15 (0DB6:585C, 0DB6:59E6, 0DB6:5A6B).
/// The original starts at 30, 25 + its 5 rows, so its first step draws nothing; the R59 box, 9 rows tall, starts at 25 + 9 to
/// rise into view the same way, and stops at the original's 16 (`spec/departures.md`, Author box with the remaster credit).
const FIRST_BOTTOM: u8 = 25 + AUTHOR_BOX_ROWS;
const KEY_BOTTOM: u8 = 16;
const STEP_MS: u32 = 100;

/// Rule 13: «(c) 1991, Rada Ltd.» with the Commersant line (0000:5BF8-5C02), and the author box only on Enter (0000:5C0A-5C11).
pub fn copyright(p: &mut Ports) {
    if message_box(p, Line::msg("str_0000_5a14"), Line::msg("str_0000_5a28")) == Key::Enter {
        show_author_credits(p);
    }
}

/// Rule 15, on a colour adapter: each step draws the box, waits 100 ms, waits for a key at bottom row 16 (no flush), and takes the
/// box off again.
fn show_author_credits(p: &mut Ports) {
    for bottom in (KEY_BOTTOM..=FIRST_BOTTOM).rev() {
        p.presenter.show(View::AuthorBox { bottom }); // orig: 0DB6:58B8-59C7
        p.clock.sleep(STEP_MS); // orig: 0DB6:59E1
        if bottom == KEY_BOTTOM {
            wait_for_key(p.input); // the key is dropped, orig: 0DB6:59ED-59F0
        }
        p.presenter.show(View::AuthorBoxOff); // orig: 0DB6:59F3-5A58
    }
}
