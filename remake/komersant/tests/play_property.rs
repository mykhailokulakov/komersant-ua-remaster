//! KOM-252 (PR1): `komersant::play`, the game loop the binary runs, opens the property screen on `4` and on F4 (`spec/exchange.md`
//! rule 14, R36), and replays checklist S6 (`spec/checklist.md` S6, run `checklist-s06`): the first F4 lists house, car, land and
//! oil; `a` sells the car; the second F4 has no car row; `z` meets the no-car gate with «Біржі».
#[allow(dead_code)]
mod support;

use adapter_messages::MessagesUk;
use app::ports::{Key, Line, Messages, Param, View};
use support::play::play;
use support::run::{run_dir, Run};

/// The views of `play` on `seed` and `keys`; the game must ask for one key more than `keys` holds.
fn play_until_out(seed: u32, keys: Vec<Key>, why: &str) -> Vec<(usize, View)> {
    let played = play(seed, keys, |input| input);
    assert!(played.ran_out, "{why}");
    played.views
}

fn at(views: &[(usize, View)], k: usize) -> Vec<&View> {
    views.iter().filter(|(n, _)| *n == k).map(|(_, v)| v).collect()
}

/// A row's amount as the uk catalogue prints it in the window.
fn shown(uk: &MessagesUk, p: &Param) -> String {
    uk.param(p).unwrap()
}

/// Checklist S6's 18 keys: F4 is key 15, `a` 16, F4 17 and `z` 18; the no-car box's key is the 19th the game asks for.
#[test]
fn checklist_s6_sells_the_car_then_has_no_car_row_and_walks() {
    let dir = run_dir("checklist-s06");
    let Run { seed, keys, .. } = Run::parse(dir.clone(), &std::fs::read_to_string(dir.join("run.in")).unwrap(), "").unwrap();
    assert_eq!((keys.len(), keys[14], keys[15], keys[16], keys[17]), (18, Key::F(4), Key::Char('a'), Key::F(4), Key::Char('z')));
    let views = play_until_out(seed, keys, "the game waits for the no-car box's key");
    let uk = MessagesUk::new().unwrap();
    let Some(View::Property { house: Some((1, house)), car: Some((5, car)), land, oil }) = at(&views, 15).into_iter().find(|v| matches!(v, View::Property { .. })) else {
        panic!("key 15: {:#?}", at(&views, 15));
    };
    let numbers = [shown(&uk, house), shown(&uk, car), shown(&uk, land), shown(&uk, oil)];
    assert_eq!(numbers.map(|s| s.split_whitespace().next().unwrap().to_string()), ["6676", "46029", "84", "177"]);
    assert!(!at(&views, 16).iter().any(|v| matches!(v, View::MessageBox { .. })), "a shows no box: {:#?}", at(&views, 16));
    assert!(at(&views, 17).iter().any(|v| matches!(v, View::Property { house: Some(_), car: None, .. })), "{:#?}", at(&views, 17));
    let walk = Line::msg("str_0000_1c48").then(Line::msg("str_0000_428f")).then(Line::msg("str_0000_1c69"));
    assert_eq!(at(&views, 18).last(), Some(&&View::MessageBox { title: Line::msg("str_0000_1c3e"), text: walk }));
}

/// `4` and F4 open the property screen after the first 10 keys of the bank-seed run; Esc there leaves it.
#[test]
fn four_and_f4_open_the_property_screen() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    for key in [Key::Char('4'), Key::F(4)] {
        let mut keys = run.keys[..10].to_vec();
        keys.extend([key, Key::Esc]);
        let views = play_until_out(run.seed, keys, &format!("{key:?}: the game asks for key 13 on the main screen"));
        let windows: Vec<usize> = views.iter().filter(|(_, v)| matches!(v, View::Property { .. })).map(|(k, _)| *k).collect();
        assert_eq!(windows, vec![11], "{key:?}: one property window, after the 11th key");
    }
}

/// F-2 in the uk catalogue: the closed box at the start of a game reads «Приходьте іншим разом! », its trailing blank kept, with
/// the empty `msg_text` after it.
#[test]
fn the_closed_box_at_the_start_keeps_its_blank() {
    let uk = MessagesUk::new().unwrap();
    assert_eq!(Line::msg("str_0000_4262").text(&uk).unwrap(), "Приходьте іншим разом! ");
}

/// The house and car values in the window print as `FormatMoney(x, 1)`: `Str(x:6:0)` and the money word (S6's 6676).
#[test]
fn the_house_value_prints_with_its_width_and_money_word() {
    let uk = MessagesUk::new().unwrap();
    let p = Param::Money(domain::money::format_money(domain::real48::Real48::from_i32(6676), true).unwrap());
    assert_eq!(shown(&uk, &p), "  6676 гривень");
}

/// KOM-254 (EX3): checklist S7 and S8 (`spec/checklist.md`, runs `checklist-s07` and `checklist-s08`, seed 78563412): F4 is key 11,
/// then `z` (or `n`), `1` and Enter sell one acre at 227 (or one barrel at 36) with no box, and the game asks for key 15 with
/// nothing more drawn, as the recordings show. The state is the checklist's predicted values; no dump of the recording shows them (S7, S8 Observed).
#[test]
fn checklist_s7_and_s8_sell_one_unit() {
    let runs = [
        ("checklist-s07", "str_0000_4295", 43602, 83, 177, (1, 0), (227, 0)),
        ("checklist-s08", "str_0000_4358", 43411, 84, 176, (0, 1), (0, 36)),
    ];
    for (run, prompt, money, land, oil, sold, result) in runs {
        let dir = run_dir(run);
        let Run { seed, keys, .. } = Run::parse(dir.clone(), &std::fs::read_to_string(dir.join("run.in")).unwrap(), "").unwrap();
        assert_eq!((keys.len(), keys[10]), (14, Key::F(4)), "{run}");
        let played = play(seed, keys, |input| input);
        assert!(played.ran_out, "{run}: the game asks for key 15");
        assert!(!played.views.iter().any(|(k, v)| *k >= 11 && matches!(v, View::MessageBox { .. })), "{run}: no box after F4");
        let after: Vec<&View> = played.views.iter().filter(|(k, _)| *k >= 12).map(|(_, v)| v).collect();
        assert_eq!(after, [&View::Text(Line::msg(prompt))], "{run}: the prompt, then nothing drawn until key 15 (no panel redraw, as recorded)");
        let g = played.state.unwrap();
        let (pl, t) = (&g.start.players[0], g.exchange.totals[0]);
        let int = domain::real48::Real48::from_i32;
        assert_eq!((pl.money, pl.land, pl.oil), (int(money), int(land), int(oil)), "{run}");
        assert_eq!((t.land_sold, t.oil_sold, t.land_result, t.oil_result), (int(sold.0), int(sold.1), int(result.0), int(result.1)), "{run}");
        assert_eq!((g.start.market.land_price, g.start.market.oil_price, g.exchange.closed), (int(227), int(36), false), "{run}");
    }
}
