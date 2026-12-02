//! KOM-245 (SC1): `komersant::play`, the game loop the binary runs, opens the secretary's report on `9` and on F9
//! (`spec/turn-calendar.md` rule 28, 0000:5BB1; R36), and the key that closes it, Esc too, is not read by the main loop.
#[allow(dead_code)]
mod support;

use app::ports::{Key, View};
use support::play::play;
use support::run::Run;

/// After the first 10 keys of the bank-seed run (the intro, the registration, the two charts and the box after them) the main
/// screen reads key 11; `9` or F9 shows one report, Esc closes it, and the game then asks the main screen for key 13 with no
/// quit box between.
#[test]
fn nine_and_f9_open_the_report_and_its_key_is_not_the_main_loops() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    for key in [Key::Char('9'), Key::F(9)] {
        let mut keys = run.keys[..10].to_vec();
        keys.extend([key, Key::Esc]);
        let played = play(run.seed, keys, |input| input);
        assert!(played.ran_out, "{key:?}: the game asks for key 13 on the main screen");
        let reports: Vec<usize> = played.views.iter().filter(|(_, v)| matches!(v, View::Secretary { .. })).map(|(k, _)| *k).collect();
        assert_eq!(reports, vec![11], "{key:?}: one report, after the 11th key");
        let boxes = played.views.iter().filter(|(k, v)| *k >= 11 && matches!(v, View::MessageBox { .. })).count();
        assert_eq!(boxes, 0, "{key:?}: Esc closed the report, not the game");
    }
}
