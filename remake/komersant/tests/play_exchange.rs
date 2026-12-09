#[allow(dead_code)]
mod support;

use adapter_messages::MessagesUk;
use app::ports::{Key, Line, MessageId, Messages, View};
use support::play::play;
use support::run::{run_dir, Run};

fn play_until_out(seed: u32, keys: Vec<Key>, why: &str) -> Vec<(usize, View)> {
    let played = play(seed, keys, |input| input);
    assert!(played.ran_out, "{why}");
    played.views
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn checklist_s4_shows_the_window_then_the_holiday_box() {
    let dir = run_dir("checklist-s04");
    let Run { seed, keys, .. } = Run::parse(dir.clone(), &support::run::read(&dir.join("run.in")).unwrap(), "").unwrap();
    assert_eq!((keys.len(), keys[10]), (11, Key::F(3)));
    let views = play_until_out(seed, keys, "the game waits for the holiday box's key");
    let at_11: Vec<&View> = views.iter().filter(|(k, _)| *k == 11).map(|(_, v)| v).collect();
    assert!(at_11.contains(&&View::Exchange { land: vec![227], oil: vec![36], land_price: 227, oil_price: 36 }), "{at_11:#?}");
    let greeting = Line::msg("str_0000_004f").then(Line::msg("ds_0002"));
    assert_eq!(at_11.last(), Some(&&View::MessageBox { title: Line::msg("str_0000_0041"), text: greeting }));
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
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

#[test]
fn refusal_line_3_ends_with_the_car_name_and_its_blanks() {
    let uk = MessagesUk::new().unwrap();
    let line = Line::msg("ds_01ee").then(Line::msg("ds_1705"));
    let text = line.box_text(&uk).unwrap();
    let name = uk.text(MessageId("ds_1705"), &[]).unwrap();
    assert!(name.ends_with(' '), "{name:?}: string[12] keeps its blanks");
    assert_eq!(text, format!("Даруйте, у нас серйозні клієнти. А тут Ваш {name}"));
}
