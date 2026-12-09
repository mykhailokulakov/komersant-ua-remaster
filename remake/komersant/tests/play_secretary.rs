#[allow(dead_code)]
mod support;

use app::ports::{Key, View};
use support::play::play;
use support::run::Run;

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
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
