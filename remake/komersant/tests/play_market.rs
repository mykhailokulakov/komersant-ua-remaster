#[allow(dead_code)]
mod support;

use app::ports::{Key, Line, Param, View};
use domain::money::format_money;
use domain::real48::Real48;
use support::play::play;
use support::run::{run_dir, Run};

fn views_after(key: Key) -> Vec<(usize, View)> {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let mut keys = run.keys[..10].to_vec();
    keys.extend([key, Key::Esc]);
    play_until_out(run.seed, keys, &format!("{key:?}: the game asks for key 13 on the main screen"))
}

fn play_until_out(seed: u32, keys: Vec<Key>, why: &str) -> Vec<(usize, View)> {
    let played = play(seed, keys, |input| input);
    assert!(played.ran_out, "{why}");
    played.views
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn checklist_s11_the_premium_calls_bankruptcy() {
    let dir = run_dir("checklist-s11");
    let Run { seed, keys, .. } = Run::parse(dir.clone(), &support::run::read(&dir.join("run.in")).unwrap(), "").unwrap();
    assert_eq!((seed, keys.len()), (0x1234_5678, 19));
    let views = play_until_out(seed, keys, "the game waits for a key at the first bankruptcy box");
    let debt = format_money(Real48::from_i32(5340).sub(Real48::from_bytes([0x8e, 0xc3, 0xa6, 0x28, 0x15, 0x60])).unwrap(), true).unwrap();
    assert_eq!(debt.number(), "-  9001");
    let last_box = views.iter().rev().find_map(|(_, v)| match v {
        View::MessageBox { title, text } => Some((title.clone(), text.clone())),
        _ => None,
    });
    assert_eq!(last_box, Some((Line::msg("str_0db6_45d2"), Line::with("str_0db6_45db", vec![Param::Money(debt)]))));
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn two_and_f2_open_the_market() {
    for key in [Key::Char('2'), Key::F(2)] {
        let views = views_after(key);
        let market: Vec<usize> = views.iter().filter(|(_, v)| matches!(v, View::Market { .. })).map(|(k, _)| *k).collect();
        assert_eq!(market, vec![11], "{key:?}: one market window, after the 11th key");
        let cells = views.iter().filter(|(k, v)| *k == 11 && matches!(v, View::MarketCell { .. })).count();
        assert_eq!(cells, 1, "{key:?}: the cursor's first cell, then Esc");
    }
}

#[test]
fn the_eleven_car_names_fill_the_market() {
    let names = [
        "ЗАЗ-968М", "ЛуАЗ-969М", "ЗАЗ-1102", "ВАЗ-2109", "Volvo 940", "BMW 535i", "Mercedes 600",
        "Audi 200", "Ford Scorpio", "Jaguar XJ", "Rolls-Royce",
    ];
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let mut c = adapter_terminal::draw::Canvas::default();
    let rows = (0..11).map(|_| app::ports::MarketRow { car_price: " 99999".into(), house_price: "  99999".into() }).collect();
    c.show(&View::Market { rows }, &uk).unwrap();
    for (k, name) in (1u8..).zip(names) {
        let row: String = c.screen.row_text(9 + k).chars().skip(15).take(49).collect();
        assert_eq!(row.trim_end(), format!("{k}. {name:<12}- 99999   I   {k}-кімн. -  99999"), "row {k}");
    }
}
