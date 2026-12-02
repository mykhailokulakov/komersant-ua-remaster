//! KOM-243 review round 1, QUAL 5: `komersant::play`, the game loop the binary runs, opens the market on `2` and on F2
//! (`spec/market.md` rule 1, R36). After the intro, the registration, the first day's two year-end charts and the box after
//! them (`str_0ab6_18df`) of a recorded run, the main loop's key shows «Ринок»'s window, and Esc there leaves it. KOM-250 (MK2):
//! checklist S11's keys buy a house whose accepted premium calls `Bankruptcy` from `play`.
#[allow(dead_code)]
mod support;

use app::ports::{Key, Line, Param, View};
use domain::money::format_money;
use domain::real48::Real48;
use support::play::play;
use support::run::{run_dir, Run};

/// The views of a game given the run's first 10 keys (the intro, the registration, the two charts and the box), then `key`
/// on the main screen and Esc; it stops when it asks for key 13.
fn views_after(key: Key) -> Vec<(usize, View)> {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let mut keys = run.keys[..10].to_vec();
    keys.extend([key, Key::Esc]);
    play_until_out(run.seed, keys, &format!("{key:?}: the game asks for key 13 on the main screen"))
}

/// `play` on `seed` and `keys`; the game must ask for one key more than `keys` holds.
fn play_until_out(seed: u32, keys: Vec<Key>, why: &str) -> Vec<(usize, View)> {
    let played = play(seed, keys, |input| input);
    assert!(played.ran_out, "{why}");
    played.views
}

/// Checklist S11 (`spec/checklist.md` lines 186-190, run `checklist-s11`): the 6-room house leaves 5340, the premium 14341.29 is
/// accepted with `1`, and the game waits at «Банкрут!» with the debt -9001.29, as the recorded dump shows («-  9001»).
#[test]
fn checklist_s11_the_premium_calls_bankruptcy() {
    // S11 has no expect.tsv: only its seed and keys are read
    let dir = run_dir("checklist-s11");
    let Run { seed, keys, .. } = Run::parse(dir.clone(), &std::fs::read_to_string(dir.join("run.in")).unwrap(), "").unwrap();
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
fn two_and_f2_open_the_market() {
    for key in [Key::Char('2'), Key::F(2)] {
        let views = views_after(key);
        let market: Vec<usize> = views.iter().filter(|(_, v)| matches!(v, View::Market { .. })).map(|(k, _)| *k).collect();
        assert_eq!(market, vec![11], "{key:?}: one market window, after the 11th key");
        let cells = views.iter().filter(|(k, v)| *k == 11 && matches!(v, View::MarketCell { .. })).count();
        assert_eq!(cells, 1, "{key:?}: the cursor's first cell, then Esc");
    }
}
