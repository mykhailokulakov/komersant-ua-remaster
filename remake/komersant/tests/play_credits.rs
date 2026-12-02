//! KOM-247 (CR1): `komersant::play`, the game loop the binary runs, opens the copyright box on `A` and on `Ф` (R49 item 4),
//! and the author box on its Enter (`spec/intro-credits.md` rules 13 to 15, 0000:5BF4-5C16). The credits themselves pass no day
//! (`app::credits::copyright` holds no `GameState`; `app/tests/credits.rs` runs it with no random draw); the clock runs on
//! during the rise, as the original's does, so the next tick may pass one.
#[allow(dead_code)]
mod support;

use app::ports::{Key, Line, View};
use support::play::play;
use support::run::Run;

/// After the first 10 keys of the bank-seed run the main screen reads key 11; `A` or `Ф` opens the copyright box, Enter (key 12)
/// raises the author box, key 13 ends its wait, and the game then asks the main screen for key 14.
#[test]
fn capital_a_and_ef_show_the_credits() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    for key in [Key::Char('A'), Key::Char('Ф')] {
        let mut keys = run.keys[..10].to_vec();
        keys.extend([key, Key::Enter, Key::Char('q')]);
        let played = play(run.seed, keys, |input| input);
        assert!(played.ran_out, "{key:?}: the game asks for key 14 on the main screen");
        let copyright = View::MessageBox { title: Line::msg("str_0000_5a14"), text: Line::msg("str_0000_5a28") };
        let boxes: Vec<usize> = played.views.iter().filter(|(_, v)| *v == copyright).map(|(k, _)| *k).collect();
        assert_eq!(boxes, vec![11], "{key:?}: one copyright box, after the 11th key");
        let rise: Vec<(usize, u8)> =
            played.views.iter().filter_map(|(k, v)| if let View::AuthorBox { bottom } = v { Some((*k, *bottom)) } else { None }).collect();
        assert_eq!(rise, (16..=34u8).rev().map(|b| (12, b)).collect::<Vec<_>>(), "{key:?}: the rise after Enter");
        let offs: Vec<usize> = played.views.iter().filter(|(_, v)| matches!(v, View::AuthorBoxOff)).map(|(k, _)| *k).collect();
        assert_eq!(offs, [vec![12; 18], vec![13]].concat(), "{key:?}: the last step comes off after key 13");
    }
}

/// `a` (61h) and `ф` open nothing: the main screen asks for key 12 at once.
#[test]
fn small_a_and_ef_open_nothing() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    for key in [Key::Char('a'), Key::Char('ф')] {
        let mut keys = run.keys[..10].to_vec();
        keys.push(key);
        let played = play(run.seed, keys, |input| input);
        assert!(played.ran_out, "{key:?}");
        assert!(!played.views.iter().any(|(k, v)| *k >= 11 && matches!(v, View::MessageBox { .. } | View::AuthorBox { .. })), "{key:?}");
    }
}
