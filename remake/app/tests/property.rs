#[allow(dead_code)]
mod support;
use app::bankruptcy::Ports;
use app::main_screen::GameState;
use app::ports::*;
use app::property::property_visit;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::exchange::Exchange;
use domain::market::Market;
use domain::money::{format_money, Magnitude};
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const BC: [u8; 6] = [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72];

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn game() -> GameState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: int(43375), land: int(84), oil: int(177), rating: Real48::from_bytes(BC), car: 5, house_rooms: 1, ..Player::default() };
    let z = Real48::ZERO;
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: z, land_fee: z, income_tax: z, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Market { car_value: int(46029), house_value: int(6676), car_price: [int(50000); 11], land_price: int(227), oil_price: int(36), ..Market::default() },
        history: PriceHistory { land: [int(227); 12], oil: [int(36); 12] },
        oil_usage: z,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 11, month: 4, year: 2000 };
    calendar.weekday = 2;
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

fn smooth_ride() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

fn key(c: char) -> Entry {
    Entry::Key(Key::Char(c))
}

fn noon() -> ScriptedClock {
    ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 })
}

fn visit(g: &mut GameState, keys: Vec<Entry>, draws: &[Draw]) -> Vec<View> {
    let (mut presenter, mut input, mut clock) = (FakePresenter::default(), FakeInput::new(keys), noon());
    let (mut random, mut speaker) = (ScriptedRandom::new(draws), FakeSpeaker::default());
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut NoLog };
    property_visit(g, &mut p).unwrap();
    input.assert_done();
    random.finish();
    presenter.views
}

fn after_window(views: &[View]) -> Vec<&'static str> {
    assert!(matches!(views[0], View::Property { .. }), "{:?}", views[0]);
    flat_ids(&views[1..])
}

fn holdings(g: &GameState) -> (Real48, u8, u8, Real48, Real48, Real48, Real48) {
    let (pl, m) = (&g.start.players[0], &g.start.market);
    (pl.money, pl.house_rooms, pl.car, m.house_value, m.car_value, pl.land, pl.oil)
}

fn money(x: Real48) -> Param {
    Param::Money(format_money(x, true).unwrap())
}

fn amount(x: Real48) -> Param {
    Param::Money(format_money(x, false).unwrap())
}

#[test]
fn the_window_shows_the_house_the_car_the_land_and_the_oil() {
    let mut g = game();
    let views = visit(&mut g, vec![Entry::Key(Key::Esc)], &[]);
    let want = View::Property { house: Some((1, money(int(6676)))), car: Some((5, money(int(46029)))), land: amount(int(84)), oil: amount(int(177)) };
    assert_eq!(views, vec![want]);
}

#[test]
fn a_row_needs_its_count_and_its_value() {
    let rows = |g: &mut GameState| match &visit(g, vec![Entry::Key(Key::Esc)], &[])[0] {
        View::Property { house, car, .. } => (house.is_some(), car.is_some()),
        v => panic!("{v:?}"),
    };
    let mut g = game();
    (g.start.players[0].house_rooms, g.start.players[0].car) = (0, 0);
    assert_eq!(rows(&mut g), (false, false), "counts 0, values set");
    let mut g = game();
    (g.start.market.house_value, g.start.market.car_value) = (Real48::ZERO, Real48::ZERO);
    assert_eq!(rows(&mut g), (false, false), "counts set, values 0.0");
}

#[test]
fn the_shown_numbers_round_their_fraction() {
    let mut g = game();
    g.start.players[0].land = int(339).div(int(4)).unwrap();
    g.start.market.car_value = int(9207).div(int(4)).unwrap();
    let View::Property { car: Some((5, Param::Money(car))), land: Param::Money(land), .. } = &visit(&mut g, vec![Entry::Key(Key::Esc)], &[])[0] else {
        panic!("no car row");
    };
    assert_eq!((land.number(), car.number()), ("    85", "  2302"));
}

#[test]
fn other_keys_are_read_again_and_esc_leaves() {
    let mut g = game();
    let keys = vec![key('x'), key('1'), Entry::Key(Key::F(4)), key('Ж'), Entry::Key(Key::Esc)];
    assert_eq!(after_window(&visit(&mut g, keys, &[])), Vec::<&str>::new());
    assert_eq!(holdings(&g), holdings(&game()));
}

#[test]
fn d_and_a_sell_with_no_check() {
    for (k, house) in [('D', true), ('d', true), ('В', true), ('в', true), ('A', false), ('a', false), ('Ф', false), ('ф', false)] {
        let mut g = game();
        g.calendar.hospital_days_left[0] = 3;
        g.calendar.weekday = 7;
        g.exchange.closed = true;
        assert_eq!(after_window(&visit(&mut g, vec![key(k)], &[])), Vec::<&str>::new(), "{k}");
        let (pl, m) = (&g.start.players[0], &g.start.market);
        if house {
            assert_eq!((pl.money, pl.house_rooms, m.house_value, pl.car), (int(50051), 0, Real48::ZERO, 5), "{k}");
        } else {
            assert_eq!((pl.money, pl.car, m.car_value, pl.house_rooms), (int(89404), 0, Real48::ZERO, 1), "{k}");
        }
    }
}

#[test]
fn d_with_no_house_adds_the_stale_value() {
    let mut g = game();
    g.start.players[0].house_rooms = 0;
    let views = visit(&mut g, vec![key('D')], &[]);
    assert!(matches!(views[0], View::Property { house: None, .. }));
    assert_eq!((g.start.players[0].money, g.start.market.house_value), (int(50051), Real48::ZERO));
}

#[test]
fn a_leaves_car_broken() {
    let mut g = game();
    g.start.market.car_broken[4] = 1;
    visit(&mut g, vec![key('a')], &[]);
    assert_eq!((g.start.players[0].car, g.start.market.car_broken[4]), (0, 1));
}

#[test]
fn treatment_comes_first() {
    let mut g = game();
    g.calendar.hospital_days_left[0] = 3;
    g.exchange.closed = true;
    g.calendar.weekday = 7;
    assert_eq!(after_window(&visit(&mut g, vec![key('Z'), key('x')], &[])), ["str_0000_1cce", "str_0000_1cd5"]);
}

#[test]
fn closed_with_the_empty_msg_text_at_the_start() {
    let mut g = game();
    g.exchange.closed = true;
    g.calendar.weekday = 7;
    let views = visit(&mut g, vec![key('n'), key('x')], &[]);
    assert_eq!(views[1], View::MessageBox { title: Line::msg("str_0000_425c"), text: Line::msg("str_0000_4262") });
    assert_eq!(views.len(), 2);
    assert_eq!(g.exchange, Exchange { closed: true, ..Default::default() });
}

#[test]
fn closed_shows_the_last_reason() {
    let mut g = game();
    g.exchange = Exchange { closed: true, closing_reason: 7, ..Default::default() };
    assert_eq!(after_window(&visit(&mut g, vec![key('z'), key('x')], &[])), ["str_0000_425c", "str_0000_4262", "str_0000_326a", "ds_1640"]);
    assert_eq!(g.exchange, Exchange { closed: true, closing_reason: 7, ..Default::default() });
}

#[test]
fn sunday_comes_before_no_car() {
    let mut g = game();
    g.calendar.weekday = 7;
    g.start.players[0].car = 0;
    assert_eq!(after_window(&visit(&mut g, vec![key('Я'), key('x')], &[])), ["str_0000_425c", "str_0000_427b"]);
}

#[test]
fn a_rich_player_without_a_car_is_told_to_walk() {
    let mut g = game();
    (g.start.players[0].rating, g.start.players[0].car) = (int(100), 0);
    assert_eq!(after_window(&visit(&mut g, vec![key('Т'), key('x')], &[])), ["str_0000_1c3e", "str_0000_1c48", "str_0000_428f", "str_0000_1c69"]);
}

#[test]
fn the_car_trouble_draw_comes_before_the_broken_test() {
    let mut g = game();
    g.start.market.car_broken[4] = 1;
    (g.start.players[0].rating, g.start.players[0].car) = (int(340), 5);
    let views = visit(&mut g, vec![key('N'), key('x')], &[smooth_ride()]);
    assert_eq!(after_window(&views), ["str_0000_1ae4", "str_0000_1aec", "ds_00df", "str_0000_1af8"]);
}

#[test]
fn the_wealth_test_comes_last() {
    let mut g = game();
    (g.start.players[0].rating, g.start.players[0].car) = (int(340), 1);
    let views = visit(&mut g, vec![key('Z'), key('x'), key('x')], &[smooth_ride(), Draw::Random { n: 5, value: 2 }]);
    assert_eq!(after_window(&views), ["str_0db6_15a7", "ds_01ee", "ds_1705", "str_0db6_15ac", "str_0db6_15b2"]);
}

#[test]
fn served_z_and_n_open_the_sale() {
    for (k, prompt, land, oil, money) in [('Z', "str_0000_4295", 83, 177, 43602), ('z', "str_0000_4295", 83, 177, 43602),
        ('Я', "str_0000_4295", 83, 177, 43602), ('я', "str_0000_4295", 83, 177, 43602), ('N', "str_0000_4358", 84, 176, 43411),
        ('n', "str_0000_4358", 84, 176, 43411), ('Т', "str_0000_4358", 84, 176, 43411), ('т', "str_0000_4358", 84, 176, 43411)] {
        let mut g = game();
        assert_eq!(after_window(&visit(&mut g, vec![key(k), line("1")], &[smooth_ride(), half()])), [prompt], "{k}");
        let pl = &g.start.players[0];
        assert_eq!((pl.money, pl.land, pl.oil), (int(money), int(land), int(oil)), "{k}");
    }
}


fn line(s: &str) -> Entry {
    Entry::Line(s.into())
}

fn bytes(b: [u8; 6]) -> Real48 {
    Real48::from_bytes(b)
}

fn half() -> Draw {
    Draw::Real(random_real_of(0x8000_0000))
}

fn zero() -> Draw {
    Draw::Real(Real48::ZERO)
}

#[test]
fn land_without_a_panic_is_sold() {
    let mut g = game();
    let views = visit(&mut g, vec![key('Z'), line("1")], &[smooth_ride(), half()]);
    assert_eq!(after_window(&views), ["str_0000_4295"]);
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.land, pl.oil), (int(43602), int(83), int(177)));
    assert_eq!((g.start.market.land_price, g.exchange.closed), (int(227), false));
    let t = g.exchange.totals[0];
    assert_eq!((t.land_sold, t.land_result, t.oil_sold, t.oil_result), (int(1), int(227), Real48::ZERO, Real48::ZERO));
}

#[test]
fn oil_without_a_panic_is_sold() {
    let mut g = game();
    let views = visit(&mut g, vec![key('т'), line("1")], &[smooth_ride(), half()]);
    assert_eq!(after_window(&views), ["str_0000_4358"]);
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.land, pl.oil), (int(43411), int(84), int(176)));
    let t = g.exchange.totals[0];
    assert_eq!((t.oil_sold, t.oil_result, t.land_sold, t.land_result), (int(1), int(36), Real48::ZERO, Real48::ZERO));
}

#[test]
fn more_than_the_holding_draws_nothing() {
    let mut g = game();
    let views = visit(&mut g, vec![key('Z'), line("85"), key('x')], &[smooth_ride()]);
    assert_eq!(after_window(&views), ["str_0000_4295", "str_0000_42a4", "str_0000_42ad"]);
    let views = visit(&mut g, vec![key('N'), line("178"), key('x')], &[smooth_ride()]);
    assert_eq!(after_window(&views), ["str_0000_4358", "str_0000_42a4", "str_0000_436a"]);
    assert_eq!((g.start.players[0].money, g.exchange.totals[0]), (int(43375), Default::default()));
    visit(&mut g, vec![key('Z'), line("84")], &[smooth_ride(), half(), zero()]);
    assert_eq!(g.start.players[0].land, Real48::ZERO);
}

#[test]
fn the_amount_is_read_within_the_bounds() {
    let mut g = game();
    let views = visit(&mut g, vec![key('Z'), line("0.5"), line("1.1E27"), line("1000"), key('x')], &[smooth_ride()]);
    assert_eq!(views.iter().filter(|v| **v == View::LineAgain).count(), 2);
    let views = visit(&mut g, vec![key('N'), line("1.1E27"), key('x')], &[smooth_ride()]);
    assert_eq!(views.iter().filter(|v| **v == View::LineAgain).count(), 0);
}

fn land_factor() -> Draw {
    Draw::Real(random_real_of(0x892F_902B))
}

fn land_panic_draws() -> [Draw; 4] {
    [smooth_ride(), zero(), zero(), land_factor()]
}

fn land_panic(answer: char) -> (GameState, Vec<View>) {
    let mut g = game();
    g.start.players[0].land = int(3000);
    let views = visit(&mut g, vec![key('Z'), line("2500"), key('x'), key('x'), key(answer)], &land_panic_draws());
    (g, views)
}

const LAND_IDS: [&str; 8] =
    ["str_0000_4295", "str_0000_42c5", "str_0000_42cc", "str_0000_42c5", "str_0000_42fb", "str_0000_4312", "str_0000_42c5", "str_0000_431c"];

fn money_shown(views: &[View]) -> (String, bool, Magnitude) {
    match params_of(views, "str_0000_4312").as_slice() {
        [ps] => match ps.as_slice() {
            [Param::Money(m)] => (m.number().to_string(), m.unit(), m.magnitude()),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_land_sale_panic_accepted_sells_at_the_fallen_price() {
    let (g, views) = land_panic('1');
    assert_eq!(after_window(&views), LAND_IDS);
    assert_eq!(params_of(&views, "str_0000_42fb"), [vec![Param::Text("3.61".into())]]);
    assert_eq!(money_shown(&views), ("    63".into(), true, Magnitude::Units { printed: 63 }));
    let fallen = bytes([0x86, 0x6a, 0xc4, 0x0a, 0xb0, 0x7b]);
    assert_eq!((g.start.market.land_price, g.start.history.land[3], g.exchange.closed), (fallen, fallen, false));
    let pl = &g.start.players[0];
    assert_eq!((pl.money, pl.land), (bytes([0x92, 0x62, 0x92, 0xf2, 0xf9, 0x43]), int(500)));
    let t = g.exchange.totals[0];
    assert_eq!((t.land_sold, t.land_result), (int(2500), bytes([0x92, 0x62, 0x92, 0x32, 0x9e, 0x19])));
}

#[test]
fn a_lowercase_y_refuses_and_uppercase_y_sells() {
    let mut g = game();
    g.start.players[0].land = int(3000);
    let views = visit(&mut g, vec![key('Z'), line("2500"), key('x'), key('x'), key('y'), key('x')], &land_panic_draws());
    assert_eq!(after_window(&views), [&LAND_IDS[..], &["str_0000_3198", "str_0000_319f"][..]].concat());
    let calmed = bytes([0x87, 0x6a, 0xc4, 0x0a, 0xb0, 0x7b]);
    assert_eq!((g.start.market.land_price, g.start.history.land[3], g.exchange.closed), (calmed, calmed, true));
    assert_eq!((g.start.players[0].money, g.start.players[0].land, g.exchange.totals[0]), (int(43375), int(3000), Default::default()));
    assert_eq!(land_panic('Y').0.start.players[0].land, int(500));
}

#[test]
fn an_oil_sale_panic_refused_doubles_the_price_and_closes() {
    let mut g = game();
    (g.start.players[0].oil, g.start.market.oil_price) = (int(200_000), int(37));
    let keys = vec![key('N'), line("150000"), key('x'), key('x'), key('x'), key('x')];
    let views = visit(&mut g, keys, &[smooth_ride(), zero(), zero(), Draw::Real(random_real_of(0xEFAA_6989))]);
    let ids = ["str_0000_4358", "str_0000_42c5", "str_0000_42cc", "str_0000_42c5", "str_0000_4382", "str_0000_4312", "str_0000_42c5",
        "str_0000_431c", "str_0000_3198", "str_0000_319f"];
    assert_eq!(after_window(&views), ids);
    assert_eq!(params_of(&views, "str_0000_4382"), [vec![Param::Text("4.81".into())]]);
    assert_eq!(money_shown(&views), ("     8".into(), true, Magnitude::Units { printed: 8 }));
    let calmed = bytes([0x84, 0x88, 0x40, 0xf7, 0x39, 0x76]);
    assert_eq!((g.start.market.oil_price, g.start.history.oil[3], g.start.history.land[3]), (calmed, calmed, int(227)));
    assert_eq!((g.exchange.closed, g.start.players[0].oil, g.start.players[0].money), (true, int(200_000), int(43375)));
    assert_eq!(g.exchange.totals[0], Default::default(), "nothing sold");
    let views = visit(&mut g, vec![key('N'), key('x')], &[]);
    assert_eq!(after_window(&views), ["str_0000_425c", "str_0000_4262"]);
}

#[test]
fn a_refused_sale_panic_shows_no_stale_reason() {
    let mut g = game();
    g.start.players[0].land = int(3000);
    g.exchange.closing_reason = 7;
    visit(&mut g, vec![key('Z'), line("2500"), key('x'), key('x'), key('x'), key('x')], &land_panic_draws());
    assert_eq!(g.exchange, Exchange { closed: true, closing_reason: 0, ..Default::default() });
    let views = visit(&mut g, vec![key('z'), key('x')], &[]);
    assert_eq!(after_window(&views), ["str_0000_425c", "str_0000_4262"]);
}

#[test]
fn the_limit_comes_from_the_holding_sold() {
    for (k, amount, holdings, left) in [('Z', "2500", (3000, 177), (500, 177)), ('N', "150000", (84, 200_000), (84, 50_000))] {
        let mut g = game();
        (g.start.players[0].land, g.start.players[0].oil) = (int(holdings.0), int(holdings.1));
        let three_quarters = Draw::Real(random_real_of(0xC000_0000));
        visit(&mut g, vec![key(k), line(amount)], &[smooth_ride(), three_quarters]);
        assert_eq!((g.start.players[0].land, g.start.players[0].oil, g.exchange.closed), (int(left.0), int(left.1), false), "{k}");
    }
}

fn run_to_box(g: &mut GameState, keys: Vec<Entry>, draws: &[Draw], want: View) {
    stop_at_box(draws, want, |presenter, random| {
        let (mut input, mut clock, mut speaker) = (FakeInput::new(keys), noon(), FakeSpeaker::default());
        let _ = property_visit(g, &mut Ports { presenter, input: &mut input, clock: &mut clock, random, speaker: &mut speaker, log: &mut NoLog });
    });
}

fn big_land() -> GameState {
    let mut g = game();
    g.start.players[0].land = int(3000);
    g
}

#[test]
fn the_sale_panic_box_comes_before_the_factor() {
    let mut g = big_land();
    let want = View::MessageBox { title: Line::msg("str_0000_42c5"), text: Line::msg("str_0000_42cc") };
    run_to_box(&mut g, vec![key('Z'), line("2500")], &[smooth_ride(), zero(), zero()], want);
    assert_eq!((g.start.market.land_price, g.start.history.land[3]), (int(227), int(227)));
}

#[test]
fn the_fallen_price_is_written_before_its_box() {
    let mut g = big_land();
    let want = land_panic('1').1.iter().find(|v| matches!(v, View::MessageBox { text, .. } if text.0.len() == 2)).unwrap().clone();
    run_to_box(&mut g, vec![key('Z'), line("2500"), key('x')], &land_panic_draws(), want);
    let fallen = bytes([0x86, 0x6a, 0xc4, 0x0a, 0xb0, 0x7b]);
    assert_eq!((g.start.market.land_price, g.start.history.land[3]), (fallen, fallen));
}

#[test]
fn nothing_is_sold_before_the_answer() {
    let mut g = big_land();
    let want = View::MessageBox { title: Line::msg("str_0000_42c5"), text: Line::msg("str_0000_431c") };
    run_to_box(&mut g, vec![key('Z'), line("2500"), key('x'), key('x')], &land_panic_draws(), want);
    assert_eq!((g.start.players[0].money, g.start.players[0].land, g.exchange.totals[0]), (int(43375), int(3000), Default::default()));
}

#[test]
fn the_calm_box_comes_before_the_flag_and_the_doubling() {
    let mut g = big_land();
    let want = View::MessageBox { title: Line::msg("str_0000_3198"), text: Line::msg("str_0000_319f") };
    run_to_box(&mut g, vec![key('Z'), line("2500"), key('x'), key('x'), key('x')], &land_panic_draws(), want);
    let fallen = bytes([0x86, 0x6a, 0xc4, 0x0a, 0xb0, 0x7b]);
    assert_eq!((g.exchange.closed, g.start.market.land_price), (false, fallen));
}

#[test]
fn zero_empty_or_esc_cancels_the_sale() {
    for (k, prompt) in [('Z', "str_0000_4295"), ('N', "str_0000_4358")] {
        for cancel in [line("0"), line(""), Entry::Key(Key::Esc)] {
            let mut g = game();
            let before = (holdings(&g), g.start.market.land_price, g.start.market.oil_price, g.start.history.land, g.start.history.oil);
            let views = visit(&mut g, vec![key(k), cancel, Entry::Key(Key::Esc)], &[smooth_ride()]);
            assert_eq!(views.iter().filter(|v| matches!(v, View::Property { .. })).count(), 2, "{k}");
            assert_eq!(flat_ids(&views).iter().filter(|id| **id == prompt).count(), 1, "{k}");
            assert!(!views.contains(&View::LineAgain), "{k}");
            assert_eq!((holdings(&g), g.start.market.land_price, g.start.market.oil_price, g.start.history.land, g.start.history.oil), before, "{k}");
            assert_eq!(g.exchange, Exchange::default(), "{k}");
        }
    }
}

#[test]
fn a_car_and_house_the_bailiff_sold_stay_gone_after_the_rebuild() {
    let mut g = game();
    g.start.players[0].money = int(-25000);
    let (mut lent_total, mut lent_balance) = (Real48::ZERO, [Real48::ZERO; domain::bankruptcy::LENT_SLOTS]);
    let mut none = ScriptedRandom::new(&[]);
    let sale = domain::bankruptcy::sell_assets(&mut g.start.players[0], &mut g.start.market, &mut lent_total, &mut lent_balance, int(2), &mut none).unwrap();
    assert!(sale.avoided && sale.lines.len() == 2);
    let pl = g.start.players[0];
    let mut rebuild = ScriptedRandom::new(&[smooth_ride(); 28]);
    domain::market::update_car_house_market(&mut g.start.market, pl.rating, pl.car, pl.house_rooms, &mut rebuild).unwrap();
    rebuild.finish();
    let views = visit(&mut g, vec![Entry::Key(Key::Esc)], &[]);
    assert!(matches!(views[0], View::Property { car: None, house: None, .. }), "{:?}", views[0]);
}
