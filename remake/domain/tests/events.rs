#[allow(dead_code)]
mod support;
use domain::bank::Accounts;
use domain::events::{
    advert, alcoholism, amount_event, bank_failure, banknote_decree, banknote_exchange, bomber, breakdown, burn_oil,
    car_accident, car_confiscated, confiscate_car, count_down, court_answer, court_costs, court_verdict, earthquake,
    end_seizure, estate, failed_bank_refund, fire_roll, food_poisoning, homeless_illness, house_fire, house_requisitioned,
    house_trouble, lose_land, lottery, neg, oil_fire, oil_shock, open_case, parcel, parcel_bomb, parcel_gift, parking_fine,
    relative_dies, repay_failed_bank, requisition_house, shop_bill, stolen_oil_found, wounded, Damage, Estate, EventState,
    Exchange, Found, Loss, OilShock, Trouble, Verdict,
};
use domain::market::Market;
use domain::real48::{Real48, Real48Error};
use domain::start::Player;
use support::{random_real_of, Draw, ScriptedRolls};

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn bytes(hex: &str) -> Real48 {
    let mut b = [0u8; 6];
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    Real48::from_bytes(b)
}

fn a() -> Real48 {
    int(49757).div(int(7)).unwrap()
}
fn u() -> Draw {
    Draw::Real(random_real_of(0x1807_2E8D))
}
fn fires() -> Draw {
    Draw::Real(random_real_of(1))
}
fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

#[test]
fn amount_event_with_negative_b_scales_by_a() {
    let mut money = int(1_000_000);
    let amount = amount_event(a(), int(-501), int(-1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!(amount, bytes("936d7adfad26"));
    assert_eq!(money, bytes("94ca4210cd20"));
    let mut money = int(1_000_000);
    amount_event(a(), int(-501), int(1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!(money, bytes("959bde77bd23"), "a gain adds");
}

#[test]
fn amount_event_with_positive_b_keeps_it() {
    let mut money = Real48::ZERO;
    let amount = amount_event(a(), int(501), int(1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!((amount, money), (bytes("8d190355995f"), bytes("8d190355995f")));
}

#[test]
fn amount_event_with_zero_b_is_a() {
    let mut money = Real48::ZERO;
    let amount = amount_event(a(), Real48::ZERO, int(1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!(amount, bytes("8d499224215e"));
}

#[test]
fn amount_event_zero_becomes_one() {
    let mut money = int(1_000_000);
    let amount = amount_event(Real48::ZERO, int(-5), int(-1), &mut money, &mut ScriptedRolls::new(&[u()])).unwrap();
    assert_eq!(amount, int(1));
    assert_eq!(money, int(999_999));
}

#[test]
fn fire_roll_with_no_house_draws_once_and_sets_nothing() {
    let mut pending = false;
    fire_roll(0, &mut pending, &mut ScriptedRolls::new(&[fires()])).unwrap();
    assert!(!pending);
}

#[test]
fn fire_roll_assigns_the_flag() {
    let mut pending = true;
    fire_roll(0, &mut pending, &mut ScriptedRolls::new(&[fires()])).unwrap();
    assert!(!pending);
}

#[test]
fn fire_roll_odds_fall_with_rooms() {
    let u_002 = Draw::Real(random_real_of(0x0083_126F));
    let mut pending = false;
    fire_roll(2, &mut pending, &mut ScriptedRolls::new(&[u_002])).unwrap();
    assert!(!pending);
    fire_roll(1, &mut pending, &mut ScriptedRolls::new(&[u_002])).unwrap();
    assert!(pending);
    fire_roll(1, &mut pending, &mut ScriptedRolls::new(&[never()])).unwrap();
    assert!(pending, "a miss leaves the flag");
}

#[test]
fn countdown_stops_at_one() {
    for (from, to) in [(5, 4), (2, 1), (1, 1), (0, 0)] {
        let mut t = from;
        count_down(&mut t);
        assert_eq!(t, to);
    }
}

fn owner() -> (Player, Market) {
    let player = Player { money: int(5296), car: 5, house_rooms: 3, ..Player::default() };
    let market = Market { car_value: int(31754).div(int(3)).unwrap(), house_value: int(31754).div(int(3)).unwrap(), ..Market::default() };
    (player, market)
}

#[test]
fn house_fire_pays_the_insured_and_leaves_the_flag() {
    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    m.house_insured = true;
    s.house_fire_pending[0] = true;
    assert_eq!(house_fire(&mut s, 0, &mut pl, &mut m, 96).unwrap(), Some(Loss { insurer_box: true }));
    assert_eq!(pl.money, bytes("8e53b81e8571"));
    assert_eq!((pl.house_rooms, m.house_value, s.house_fire_pending[0], m.house_insured), (0, Real48::ZERO, false, true));
}

#[test]
fn house_fire_needs_a_pending_fire() {
    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    assert_eq!(house_fire(&mut s, 0, &mut pl, &mut m, 96).unwrap(), None);
    assert_eq!(pl.house_rooms, 3);
    s.house_fire_pending[0] = true;
    assert_eq!(house_fire(&mut s, 0, &mut pl, &mut m, 96).unwrap(), Some(Loss { insurer_box: false }));
    assert_eq!((pl.money, pl.house_rooms), (int(5296), 0));
}

#[test]
fn car_accident_pays_and_shows_by_the_car_flag() {
    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    m.car_insured = true;
    let loss = car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[fires()])).unwrap();
    assert_eq!(loss, Some(Loss { insurer_box: true }), "paid, so the box");
    assert_eq!(pl.money, bytes("8e53b81e8571"));
    assert_eq!((pl.car, m.car_value, s.car_accident[0], m.car_insured), (0, Real48::ZERO, false, true));

    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    m.house_insured = true;
    let loss = car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[fires()])).unwrap();
    assert_eq!(loss, Some(Loss { insurer_box: false }), "the house policy neither pays nor shows the box");
    assert_eq!((pl.money, pl.car, m.house_insured), (int(5296), 0, true));
}

#[test]
fn car_accident_odds_follow_the_car() {
    let (mut pl, mut m) = owner();
    pl.car = 1;
    pl.house_rooms = 7;
    let mut s = EventState::default();
    let u_002 = Draw::Real(random_real_of(0x0083_126F));
    assert_eq!(car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[u_002])).unwrap(), Some(Loss { insurer_box: false }));
    let (mut pl, mut m) = owner();
    pl.car = 7;
    pl.house_rooms = 1;
    assert_eq!(car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[u_002])).unwrap(), None, "car 7: 0.00018");
}

#[test]
fn car_accident_needs_a_car_and_a_hit() {
    let (mut pl, mut m) = owner();
    let mut s = EventState::default();
    assert_eq!(car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[never()])).unwrap(), None);
    assert_eq!(pl.car, 5);
    pl.car = 0;
    assert_eq!(car_accident(&mut s, 0, &mut pl, &mut m, 96, &mut ScriptedRolls::new(&[fires()])).unwrap(), None);
}

#[test]
fn one_insurance_byte_serves_every_player() {
    let mut s = EventState::default();
    s.house_fire_pending[1] = true;
    let (mut second, mut m) = owner();
    m.house_insured = true;
    assert_eq!(house_fire(&mut s, 1, &mut second, &mut m, 96).unwrap(), Some(Loss { insurer_box: true }));
    assert_eq!(second.money, bytes("8e53b81e8571"));
    m.house_insured = false;
    let (mut first, fresh) = owner();
    m.house_value = fresh.house_value;
    s.house_fire_pending[0] = true;
    assert_eq!(house_fire(&mut s, 0, &mut first, &mut m, 96).unwrap(), Some(Loss { insurer_box: false }));
    assert_eq!(first.money, int(5296), "player 1 is no longer insured");
}

fn u_002() -> Draw {
    Draw::Real(random_real_of(0x0083_126F))
}

#[test]
fn relative_dies_rolls_twelve_then_six() {
    let script = [u_002(), Draw::Random { n: 12, value: 11 }, Draw::Random { n: 6, value: 3 }];
    assert_eq!(relative_dies(&mut ScriptedRolls::new(&script)), Some(4));
    assert_eq!(relative_dies(&mut ScriptedRolls::new(&[never()])), None);
}

#[test]
fn estate_inherits_when_the_draw_is_below_eight_over_bc() {
    let u = Draw::Real(random_real_of(0x0123_4567));
    let mut pl = Player { money: int(5296), rating: int(100), ..Player::default() };
    let got = estate(&mut pl, int(77), &mut ScriptedRolls::new(&[u, u])).unwrap();
    assert_eq!(got, Estate::Legacy(bytes("8b4cc9388e34")));
    assert_eq!(pl.money, bytes("8d53328ea352"));
}

#[test]
fn estate_charges_the_debts_otherwise() {
    let mut pl = Player { money: int(31).div(int(7)).unwrap(), rating: a(), ..Player::default() };
    let lent = int(1_234_577).div(int(7)).unwrap();
    let got = estate(&mut pl, lent, &mut ScriptedRolls::new(&[u(), u()])).unwrap();
    assert_eq!(got, Estate::Debts(bytes("8c0898e70039")));
    assert_eq!(pl.money, bytes("8c512a0cbab8"));
}

#[test]
fn estate_with_zero_bc_halts_before_its_draw() {
    let mut pl = Player { money: int(5296), ..Player::default() };
    assert_eq!(estate(&mut pl, int(77), &mut ScriptedRolls::new(&[])), Err(Real48Error::DivZero));
}

#[test]
fn neg_flips_the_sign_only_when_not_zero() {
    assert_eq!(neg(Real48::ZERO).to_bytes(), [0; 6]);
    assert_eq!(neg(bytes("000000000012")).to_bytes(), bytes("000000000012").to_bytes());
    assert_eq!(neg(int(5)), int(-5));
    assert_eq!(neg(int(-5)), int(5));
}

fn lender() -> Accounts {
    let mut a = Accounts::default();
    a.lent_total = int(1_234_577).div(int(7)).unwrap();
    a.lent_balance = [int(9); 12];
    a.lent_rate = [4; 12];
    a.lent_due_day = [15; 12];
    a
}

#[test]
fn bank_failure_draws_nothing_with_nothing_lent() {
    let mut a = Accounts::default();
    assert!(!bank_failure(&a, int(100), &mut ScriptedRolls::new(&[])).unwrap());
    assert_eq!(a, Accounts::default());
}

#[test]
fn bank_failure_chance_follows_bc() {
    let mut a = lender();
    assert!(!bank_failure(&a, int(10), &mut ScriptedRolls::new(&[u_002()])).unwrap());
    assert_eq!(a, lender());
}

#[test]
fn bank_failure_draws_u1_before_u2_and_zeroes_the_slots() {
    let mut a = lender();
    let mut money = int(5296);
    let script = [u_002(), Draw::Real(random_real_of(0x52E6_B438)), Draw::Real(random_real_of(0xF2A7_4DE4))];
    let mut rolls = ScriptedRolls::new(&script);
    assert!(bank_failure(&a, int(100), &mut rolls).unwrap());
    assert_eq!(a, lender(), "the check leaves lent_total for the first box");
    assert_eq!(failed_bank_refund(&mut a, &mut rolls).unwrap(), bytes("91928cfe9725"));
    assert_eq!((a.lent_total, money), (bytes("91928cfe9725"), int(5296)));
    repay_failed_bank(&mut a, &mut money).unwrap();
    assert_eq!(money, bytes("91928cfeef2f"));
    assert_eq!((a.lent_total, a.lent_balance), (Real48::ZERO, [Real48::ZERO; 12]));
    assert_eq!((a.lent_rate, a.lent_due_day), ([4; 12], [15; 12]));
}

#[test]
fn car_and_house_are_seized_by_bc() {
    let (mut pl, mut m) = owner();
    assert!(car_confiscated(int(100), &mut ScriptedRolls::new(&[u_002()])).unwrap());
    confiscate_car(&mut pl, &mut m);
    assert!(house_requisitioned(int(100), &mut ScriptedRolls::new(&[u_002()])).unwrap());
    requisition_house(&mut pl, &mut m);
    assert_eq!((pl.car, m.car_value, pl.house_rooms, m.house_value), (0, Real48::ZERO, 0, Real48::ZERO));
    assert!(car_confiscated(int(100), &mut ScriptedRolls::new(&[u_002()])).unwrap(), "no car: fires all the same");
    assert!(!car_confiscated(int(10), &mut ScriptedRolls::new(&[u_002()])).unwrap());
    assert!(!house_requisitioned(int(10), &mut ScriptedRolls::new(&[u_002()])).unwrap());
}

#[test]
fn banknote_decree_rolls_the_newspaper_after_its_chance() {
    assert_eq!(banknote_decree(int(100), &mut ScriptedRolls::new(&[u_002()])).unwrap(), None);
    let script = [u_002(), Draw::Random { n: 10, value: 6 }];
    assert_eq!(banknote_decree(int(1000), &mut ScriptedRolls::new(&script)).unwrap(), Some(7));
}

#[test]
fn banknote_exchange_takes_a_share_and_gives_part_back() {
    let money = int(49822).div(int(7)).unwrap();
    let script = [Draw::Random { n: 30, value: 3 }, u()];
    let x = banknote_exchange(money, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(x, Exchange { lost: bytes("8a7d76015167"), back: bytes("8a72bbda201c") });
    assert_eq!(money.sub(x.lost).unwrap().add(x.back).unwrap(), bytes("8d79df680555"), "as the caller applies them");
}

#[test]
fn the_advert_shows_below_one_fifth() {
    assert!(advert(&mut ScriptedRolls::new(&[u_002()])));
    assert!(!advert(&mut ScriptedRolls::new(&[never()])));
}

fn oil_market() -> Market {
    Market { oil_price: int(41), ..Market::default() }
}

#[test]
fn oil_shock_draws_its_chance_before_the_oil_test() {
    for (draw, oil) in [(never(), 5000), (fires(), 1000)] {
        let mut m = oil_market();
        assert_eq!(oil_shock(int(oil), &mut m, &mut ScriptedRolls::new(&[draw])).unwrap(), None);
        assert_eq!(m.oil_price, int(41));
    }
}

#[test]
fn oil_shock_rounds_a_rise() {
    let mut m = oil_market();
    let script = [fires(), Draw::Random { n: 4, value: 1 }, never(), Draw::Random { n: 5, value: 2 }];
    let got = oil_shock(int(1001), &mut m, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(got, Some(OilShock { factor: bytes("82e27a14ae07"), fell: false, news: 3, city: None }));
    assert_eq!(m.oil_price, int(87));
}

#[test]
fn oil_shock_rounds_a_fall_and_names_a_city_after_news_four() {
    let mut m = oil_market();
    let script = [fires(), Draw::Random { n: 4, value: 1 }, u_002(), Draw::Random { n: 5, value: 3 }, Draw::Random { n: 10, value: 2 }];
    let got = oil_shock(int(1001), &mut m, &mut ScriptedRolls::new(&script)).unwrap();
    assert_eq!(got, Some(OilShock { factor: bytes("82e27a14ae07"), fell: true, news: 4, city: Some(3) }));
    assert_eq!(m.oil_price, int(19));
}

#[test]
fn oil_shock_rounds_a_tie_away_from_zero() {
    for (price, fall) in [("86b2cf213523", never()), ("8815ae476137", u_002())] {
        let mut m = Market { oil_price: bytes(price), ..Market::default() };
        let script = [fires(), Draw::Random { n: 4, value: 1 }, fall, Draw::Random { n: 5, value: 2 }];
        oil_shock(int(1001), &mut m, &mut ScriptedRolls::new(&script)).unwrap();
        assert_eq!(m.oil_price, int(87), "from {price}");
    }
}

fn u2() -> Draw {
    Draw::Real(random_real_of(0x52E6_B438))
}

#[test]
fn shop_bill_charges_by_the_shop() {
    let mut pl = Player { money: a(), rating: int(100), ..Player::default() };
    let script = [u_002(), Draw::Random { n: 8, value: 6 }, u2()];
    assert_eq!(shop_bill(&mut pl, &mut ScriptedRolls::new(&script)).unwrap(), Some((7, bytes("82eba844a272"))));
    assert_eq!(pl.money, bytes("8db449d0025e"));
    pl.rating = int(10);
    assert_eq!(shop_bill(&mut pl, &mut ScriptedRolls::new(&[u_002()])).unwrap(), None);
}

#[test]
fn parking_fine_draws_before_it_tests_the_car() {
    let mut pl = Player { money: a(), rating: int(100), ..Player::default() };
    assert_eq!(parking_fine(&mut pl, &mut ScriptedRolls::new(&[u_002()])).unwrap(), None);
    assert_eq!(pl.money, a());
    pl.car = 5;
    assert_eq!(parking_fine(&mut pl, &mut ScriptedRolls::new(&[u_002(), u2()])).unwrap(), Some(bytes("816c1a5de915")));
    assert_eq!(pl.money, bytes("8d77fcc5175e"));
    pl.rating = int(10);
    assert_eq!(parking_fine(&mut pl, &mut ScriptedRolls::new(&[u_002()])).unwrap(), None, "0.0005 at BC 10");
}

#[test]
fn lottery_wins_after_march() {
    let mut pl = Player { money: a(), rating: int(1), ..Player::default() };
    assert_eq!(lottery(&mut pl, 3, &mut ScriptedRolls::new(&[])).unwrap(), None);
    assert_eq!(lottery(&mut pl, 4, &mut ScriptedRolls::new(&[u_002(), u2()])).unwrap(), Some(bytes("93706d189c1e")));
    assert_eq!(pl.money, bytes("93b9ff9c1422"));
    pl.rating = int(100);
    assert_eq!(lottery(&mut pl, 4, &mut ScriptedRolls::new(&[u_002()])).unwrap(), None);
}

#[test]
fn lottery_with_zero_bc_halts_before_its_draw() {
    let mut pl = Player { money: a(), ..Player::default() };
    assert_eq!(lottery(&mut pl, 4, &mut ScriptedRolls::new(&[])), Err(Real48Error::DivZero));
}


fn below_5pc() -> Draw {
    Draw::Real(random_real_of(0x0CCC_CCCC))
}
fn above_5pc() -> Draw {
    Draw::Real(random_real_of(0x0CCC_CCCD))
}
fn roll(n: u16, k: u16) -> Draw {
    Draw::Random { n, value: k - 1 }
}

#[test]
fn homeless_illness_draws_only_without_a_house() {
    assert_eq!(homeless_illness(3, &mut ScriptedRolls::new(&[])), None);
    assert_eq!(homeless_illness(0, &mut ScriptedRolls::new(&[above_5pc()])), None);
    assert_eq!(homeless_illness(0, &mut ScriptedRolls::new(&[below_5pc(), roll(6, 4), roll(14, 14)])), Some((4, 24)));
}

#[test]
fn food_poisoning_only_at_five_visits() {
    for v in [4, 6] {
        let mut visits = v;
        assert_eq!(food_poisoning(&mut visits, &mut ScriptedRolls::new(&[])), None);
    }
    let mut visits = 5;
    assert_eq!(food_poisoning(&mut visits, &mut ScriptedRolls::new(&[above_5pc()])), None);
    assert_eq!(visits, 5);
    assert_eq!(food_poisoning(&mut visits, &mut ScriptedRolls::new(&[below_5pc(), roll(10, 10), roll(7, 1)])), Some((10, 11)));
    assert_eq!(visits, 6);
}

#[test]
fn alcoholism_draws_its_roll_before_it_tests_the_visits() {
    let mut visits = 0;
    assert_eq!(alcoholism(&mut visits, &mut ScriptedRolls::new(&[roll(5, 1)])), None);
    let mut visits = 20;
    assert_eq!(alcoholism(&mut visits, &mut ScriptedRolls::new(&[roll(5, 5)])), None);
    let mut visits = 21;
    let above = Draw::Real(random_real_of(0x0147_AE15));
    assert_eq!(alcoholism(&mut visits, &mut ScriptedRolls::new(&[roll(5, 5), above])), None);
    assert_eq!(visits, 21);
    let below = Draw::Real(random_real_of(0x0147_AE14));
    assert_eq!(alcoholism(&mut visits, &mut ScriptedRolls::new(&[roll(5, 5), below, roll(10, 10)])), Some(30));
    assert_eq!(visits, 0);
}

#[test]
fn house_trouble_runs_only_with_no_oil() {
    let cent = int(1).div(int(100)).unwrap();
    assert_eq!(house_trouble(cent, 3, 1, &mut ScriptedRolls::new(&[])), None);
    assert_eq!(house_trouble(Real48::ZERO, 0, 1, &mut ScriptedRolls::new(&[below_5pc()])), None);
    assert_eq!(house_trouble(Real48::ZERO, 3, 1, &mut ScriptedRolls::new(&[above_5pc()])), None);
    for month in [1, 2, 10, 11, 12] {
        let script = [below_5pc(), roll(6, 2), roll(10, 1)];
        assert_eq!(house_trouble(Real48::ZERO, 3, month, &mut ScriptedRolls::new(&script)), Some(Trouble::Cold(2, 8)), "month {month}");
    }
    for month in [3, 9] {
        assert_eq!(house_trouble(Real48::ZERO, 3, month, &mut ScriptedRolls::new(&[below_5pc()])), Some(Trouble::Breakdown), "month {month}");
    }
}

#[test]
fn a_breakdown_floods_or_lets_a_burglar_in() {
    let house = int(1_234_577).div(int(7)).unwrap();
    let mut money = int(1_000_000);
    let got = breakdown(&mut money, house, &mut ScriptedRolls::new(&[roll(4, 1), u2()])).unwrap();
    assert_eq!((got, money), (Damage::Flood(bytes("911ab076e40d")), bytes("94fd29716762")));
    for k in [2, 4] {
        let mut money = int(121_527).div(int(73)).unwrap();
        let script = [roll(4, k), Draw::Real(random_real_of(0x8EC4_3533))];
        let got = breakdown(&mut money, house, &mut ScriptedRolls::new(&script)).unwrap();
        assert_eq!((got, money), (Damage::Burglary(bytes("8858557fbf78")), bytes("8b5c232c0031")), "Roll(4) = {k}");
    }
}

fn stolen() -> EventState {
    let mut s = EventState::default();
    s.stolen_oil_timer[0] = 1;
    s.stolen_oil_flag[0] = true;
    s.oil_offer_barrels[0] = int(10);
    s
}

#[test]
fn stolen_oil_is_seized_when_its_timer_is_one() {
    let mut s = stolen();
    s.stolen_oil_timer[0] = 2;
    let mut oil = int(100);
    assert_eq!(stolen_oil_found(&mut s, 0, &mut oil), Ok(None));
    let mut s = stolen();
    assert_eq!(stolen_oil_found(&mut s, 0, &mut oil), Ok(Some(Found::Seized)));
    assert_eq!((oil, s.oil_offer_barrels[0]), (int(90), Real48::ZERO));
}

#[test]
fn only_the_digit_one_takes_the_seizure_to_court() {
    let mut s = stolen();
    let (mut oil, mut money) = (int(90), int(1000));
    assert_eq!(court_answer(&mut s, 0, true, oil, &mut money, int(41), &mut ScriptedRolls::new(&[])), Ok(None));
    end_seizure(&mut s, 0, false, &mut oil, &mut ScriptedRolls::new(&[roll(5, 3)]));
    assert_eq!((s.court_case_pending[0], s.stolen_oil_timer[0], s.stolen_oil_flag[0]), (true, 8, false));
    let mut s = stolen();
    assert_eq!(court_answer(&mut s, 0, false, oil, &mut money, int(41), &mut ScriptedRolls::new(&[])), Ok(None));
    end_seizure(&mut s, 0, false, &mut oil, &mut ScriptedRolls::new(&[]));
    assert_eq!((s.court_case_pending[0], s.stolen_oil_timer[0], s.stolen_oil_flag[0]), (false, 0, false));
    assert_eq!((oil, money), (int(90), int(1000)));
}

#[test]
fn oil_below_zero_after_a_seizure_is_fined() {
    let mut s = stolen();
    let (mut oil, mut money) = (int(3), int(1000));
    stolen_oil_found(&mut s, 0, &mut oil).unwrap();
    assert_eq!(oil, int(-7));
    assert_eq!(court_answer(&mut s, 0, false, oil, &mut money, int(41), &mut ScriptedRolls::new(&[u2()])), Ok(Some(int(287))));
    assert_eq!((oil, money), (int(-7), int(713)), "the oil stays until the fine's box is gone");
    end_seizure(&mut s, 0, true, &mut oil, &mut ScriptedRolls::new(&[]));
    assert_eq!(oil, Real48::ZERO);
}

#[test]
fn without_stolen_oil_the_court_opens_the_case() {
    let mut s = stolen();
    s.stolen_oil_flag[0] = false;
    let mut oil = int(100);
    assert_eq!(stolen_oil_found(&mut s, 0, &mut oil), Ok(Some(Found::CaseOpened)));
    assert_eq!((s.court_timer[0], s.stolen_oil_timer[0]), (0, 1));
    open_case(&mut s, 0, &mut ScriptedRolls::new(&[roll(20, 20)]));
    assert_eq!((s.court_timer[0], s.stolen_oil_timer[0], oil), (30, 0, int(100)));
}

fn case(barrels: Real48, price: Real48) -> EventState {
    let mut s = EventState::default();
    s.court_timer[0] = 1;
    s.court_case_pending[0] = true;
    s.oil_offer_barrels[0] = barrels;
    s.oil_offer_price = price;
    s
}

fn loses() -> Draw {
    Draw::Real(random_real_of(0x1999_9999))
}
fn wins() -> Draw {
    Draw::Real(random_real_of(0x1999_999A))
}

#[test]
fn the_verdict_reads_the_offer_price_as_it_stands() {
    let (b, p) = (int(3463).div(int(76)).unwrap(), int(824_674).div(int(76)).unwrap());
    let mut s = case(b, p);
    s.court_timer[0] = 2;
    assert_eq!(court_verdict(&mut s, 0, &mut ScriptedRolls::new(&[])), Ok(None));
    let u = Draw::Real(random_real_of(0x2BFF_90AE));
    let mut s = case(b, p);
    let v = court_verdict(&mut s, 0, &mut ScriptedRolls::new(&[loses()])).unwrap().unwrap();
    assert_eq!(v, Verdict { won: false, value: bytes("93dfd6256c71") });
    assert_eq!((s.court_timer[0], s.court_case_pending[0]), (0, false));
    let (mut deal, mut money) = (int(5), int(1000));
    assert_eq!(court_costs(v, &mut deal, &mut money, &mut ScriptedRolls::new(&[u])), Ok(bytes("8a07ea8cb154")));
    assert_eq!((money, deal), (int(1000), int(5)), "a lost case pays nothing back");
    assert_eq!(money.sub(bytes("8a07ea8cb154")).unwrap(), bytes("88e457cc3915"), "the costs, as the caller takes them");
    let mut s = case(b, int(41));
    let v = court_verdict(&mut s, 0, &mut ScriptedRolls::new(&[loses()])).unwrap().unwrap();
    let mut money = int(1000);
    assert_eq!(court_costs(v, &mut deal, &mut money, &mut ScriptedRolls::new(&[u])), Ok(bytes("83141734bf06")));
}

#[test]
fn a_won_case_pays_the_deal_back_then_the_costs() {
    let mut s = case(int(15430).div(int(42)).unwrap(), int(871_095).div(int(42)).unwrap());
    let v = court_verdict(&mut s, 0, &mut ScriptedRolls::new(&[wins()])).unwrap().unwrap();
    assert!(v.won);
    let (mut deal, mut money) = (int(47505).div(int(21)).unwrap(), int(940_587).div(int(21)).unwrap());
    let u = Draw::Real(random_real_of(0x4B06_29A8));
    assert_eq!(court_costs(v, &mut deal, &mut money, &mut ScriptedRolls::new(&[u])), Ok(bytes("91177f9e165a")));
    assert_eq!((money.sub(bytes("91177f9e165a")).unwrap(), deal), (bytes("902efe3c61fc"), Real48::ZERO));
}


fn seed(s: u32) -> Draw {
    Draw::Real(random_real_of(s))
}
fn bc() -> Real48 {
    int(37).div(int(10)).unwrap()
}

#[test]
fn the_depot_fire_needs_more_than_900_barrels_and_u_below_0_001() {
    assert!(!oil_fire(int(900), &mut ScriptedRolls::new(&[])));
    assert!(oil_fire(int(901), &mut ScriptedRolls::new(&[seed(0x0041_8937)])));
    assert!(!oil_fire(int(901), &mut ScriptedRolls::new(&[seed(0x0041_8938)])));
}

#[test]
fn the_fire_burns_half_the_oil_times_u_plus_a_hundredth() {
    let oil = int(1_234_577).div(int(7)).unwrap();
    let burnt = burn_oil(oil, &mut ScriptedRolls::new(&[seed(0x795B_929F)])).unwrap();
    assert_eq!((burnt, oil.sub(burnt).unwrap()), (bytes("90990fa72f2a"), bytes("92ac601fb001")));
}

#[test]
fn the_earthquake_needs_more_than_200_acres_and_u_below_bc_times_0_00004() {
    let mut pl = Player { land: int(200), rating: bc(), ..Player::default() };
    assert!(!earthquake(&pl, &mut ScriptedRolls::new(&[])).unwrap());
    pl.land = int(201);
    assert!(earthquake(&pl, &mut ScriptedRolls::new(&[seed(0x0009_B307)])).unwrap());
    assert!(!earthquake(&pl, &mut ScriptedRolls::new(&[seed(0x0009_B308)])).unwrap());
}

#[test]
fn the_bomber_needs_more_than_600_acres_and_u_below_bc_times_0_00002() {
    let mut pl = Player { land: int(600), rating: bc(), ..Player::default() };
    assert!(!bomber(&pl, &mut ScriptedRolls::new(&[])).unwrap());
    pl.land = int(601);
    assert!(bomber(&pl, &mut ScriptedRolls::new(&[seed(0x0004_D983)])).unwrap());
    assert!(!bomber(&pl, &mut ScriptedRolls::new(&[seed(0x0004_D984)])).unwrap());
}

#[test]
fn the_land_bound_is_the_low_word_of_half_the_land() {
    let land = int(131_082);
    let lost = lose_land(land, int(100), &mut ScriptedRolls::new(&[Draw::Random { n: 5, value: 3 }])).unwrap();
    assert_eq!((lost, land.sub(lost).unwrap()), (bytes("8ba4703d3a24"), bytes("913d0a17747d")));
}

#[test]
fn at_a_multiple_of_65536_the_land_bound_is_random_0() {
    for (divisor, lost, left) in [(100, "8c713d0ad723", "920ad7a3707d"), (10, "8fcdcccccc4c", "926666666666")] {
        let land = int(262_144);
        let got = lose_land(land, int(divisor), &mut ScriptedRolls::new(&[Draw::Random { n: 0, value: 0 }])).unwrap();
        assert_eq!((got, land.sub(got).unwrap()), (bytes(lost), bytes(left)), "divisor {divisor}");
    }
}

#[test]
fn the_bomber_loses_random_half_the_land_plus_a_tenth() {
    let land = int(1001);
    let lost = lose_land(land, int(10), &mut ScriptedRolls::new(&[Draw::Random { n: 501, value: 400 }])).unwrap();
    assert_eq!((lost, land.sub(lost).unwrap()), (bytes("89cdcccc0c7a"), bytes("89333333737a")));
}

#[test]
fn the_parcel_charges_a_delivery_fee_of_bc_times_10_up_to_six_times() {
    let mut pl = Player { money: int(43375), rating: int(342).div(int(22)).unwrap(), ..Player::default() };
    assert_eq!(parcel(&mut pl, &mut ScriptedRolls::new(&[seed(0x0020_C49C)])).unwrap(), None);
    let fee = parcel(&mut pl, &mut ScriptedRolls::new(&[seed(0x0020_C49B), seed(0x6513_270F)])).unwrap();
    assert_eq!((fee, pl.money), (Some(bytes("89f5bf872b67")), bytes("9080f0a8a027")));
}

#[test]
fn the_gift_is_half_the_land_the_money_buys_times_u_plus_40() {
    let money = int(751_904);
    assert_eq!(parcel_gift(money, int(914), &mut ScriptedRolls::new(&[seed(0xCCCC_CCCD)])).unwrap(), None);
    let acres = parcel_gift(money, int(914), &mut ScriptedRolls::new(&[seed(0xCCCC_CCCC), seed(0xB0C1_1FDF)])).unwrap().unwrap();
    assert_eq!((acres, int(84).add(acres).unwrap()), (bytes("891b95d7ff21"), bytes("891b95d7ff4b")));
}

#[test]
fn the_land_left_is_the_land_less_the_whole_loss() {
    let land = int(107_019);
    let lost = lose_land(land, int(10), &mut ScriptedRolls::new(&[Draw::Random { n: 53510, value: 44140 }])).unwrap();
    assert_eq!((lost, land.sub(lost).unwrap()), (bytes("906766e63956"), bytes("90999919d14b")));
}

#[test]
fn the_bomb_zeroes_car_and_house() {
    let mut pl = Player { car: 5, house_rooms: 3, money: int(1000), ..Player::default() };
    let mut m = Market { car_value: int(4000), house_value: int(2000), land_price: int(300), ..Market::default() };
    parcel_bomb(&mut pl, &mut m);
    assert_eq!((pl.car, pl.house_rooms, m.car_value, m.house_value), (0, 0, Real48::ZERO, Real48::ZERO));
    assert_eq!((pl.money, m.land_price), (int(1000), int(300)));
}

#[test]
fn the_bomb_wounds_below_one_tenth_for_12_to_24_days() {
    assert_eq!(wounded(&mut ScriptedRolls::new(&[seed(0x1999_999A)])), None);
    assert_eq!(wounded(&mut ScriptedRolls::new(&[seed(0x1999_9999), Draw::Random { n: 12, value: 11 }])), Some(24));
}
