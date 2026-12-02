//! KOM-244 (EX1): `komersant::play`, the game loop the binary runs, opens the exchange on `3` and on F3 (`spec/exchange.md` rule
//! 1, R36), and replays checklist S4 (`spec/checklist.md` S4, run `checklist-s04`): on 1 January 2000 the window shows land 227
//! and oil 36, then the holiday box ends the visit.
#[allow(dead_code)]
mod support;

use adapter_messages::MessagesUk;
use app::ports::{Key, Line, MessageId, Messages, View};
use support::play::play;
use support::run::{run_dir, Run};

/// The views of `play` on `seed` and `keys`; the game must ask for one key more than `keys` holds.
fn play_until_out(seed: u32, keys: Vec<Key>, why: &str) -> Vec<(usize, View)> {
    let played = play(seed, keys, |input| input);
    assert!(played.ran_out, "{why}");
    played.views
}

/// Checklist S4's 11 keys: the 11th, F3, shows the window with the recorded prices, then «Зі святом!» / «З Новим роком!», whose
/// key is the 12th the game asks for.
#[test]
fn checklist_s4_shows_the_window_then_the_holiday_box() {
    let dir = run_dir("checklist-s04");
    let Run { seed, keys, .. } = Run::parse(dir.clone(), &std::fs::read_to_string(dir.join("run.in")).unwrap(), "").unwrap();
    assert_eq!((keys.len(), keys[10]), (11, Key::F(3)));
    let views = play_until_out(seed, keys, "the game waits for the holiday box's key");
    let at_11: Vec<&View> = views.iter().filter(|(k, _)| *k == 11).map(|(_, v)| v).collect();
    assert!(at_11.contains(&&View::Exchange { land: vec![227], oil: vec![36], land_price: 227, oil_price: 36 }), "{at_11:#?}");
    let greeting = Line::msg("str_0000_004f").then(Line::msg("ds_0002"));
    assert_eq!(at_11.last(), Some(&&View::MessageBox { title: Line::msg("str_0000_0041"), text: greeting }));
}

/// `3` and F3 open the exchange after the first 10 keys of the bank-seed run (the intro, the registration, the two charts and
/// the box after them); 1 January is a holiday, so its box follows, and Esc there closes it.
#[test]
fn three_and_f3_open_the_exchange() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    for key in [Key::Char('3'), Key::F(3)] {
        let mut keys = run.keys[..10].to_vec();
        keys.extend([key, Key::Esc]);
        let views = play_until_out(run.seed, keys, &format!("{key:?}: the game asks for key 13 on the main screen"));
        let windows: Vec<usize> = views.iter().filter(|(_, v)| matches!(v, View::Exchange { .. })).map(|(k, _)| *k).collect();
        assert_eq!(windows, vec![11], "{key:?}: one exchange window, after the 11th key");
    }
}

/// Rule 21, line 3, in the uk catalogue: «Даруйте, у нас серйозні клієнти. А тут Ваш » and the car name with its trailing blanks,
/// as the message box prints it.
#[test]
fn refusal_line_3_ends_with_the_car_name_and_its_blanks() {
    let uk = MessagesUk::new().unwrap();
    let line = Line::msg("ds_01ee").then(Line::msg("ds_1705"));
    let text = line.box_text(&uk).unwrap();
    let name = uk.text(MessageId("ds_1705"), &[]).unwrap();
    assert!(name.ends_with(' '), "{name:?}: string[12] keeps its blanks");
    assert_eq!(text, format!("Даруйте, у нас серйозні клієнти. А тут Ваш {name}"));
}
