//! `ShowToolkitAdvert` (0DB6:61CC), the authors' toolkit advert at a normal end (`spec/intro-credits.md` rule 18): two screens,
//! each ended by a key. No day passes and nothing is drawn from the game's random stream.
use crate::bankruptcy::Ports;
use crate::ports::{wait_for_key, View};

/// Screen 1 and its key (0DB6:631D), then screen 2 and its key (0DB6:63A8); neither read is flushed first, and both keys are
/// dropped (stored in `last_key`, DS:1D0F, which nothing reads after).
pub fn show_toolkit_advert(p: &mut Ports) {
    p.presenter.show(View::ToolkitAdvert); // orig: 0DB6:61D6-630D
    wait_for_key(p.input);
    p.presenter.show(View::ToolkitAdvertMore); // orig: 0DB6:6323-63A4
    wait_for_key(p.input);
}
