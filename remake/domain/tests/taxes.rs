//! KOM-105: the month-end charges (`spec/taxes.md` rules 1-10, fault 1); KOM-166 case 3: the tax-rate event (rule 11, fault 2). Expected values are worked out by hand from the rules,
//! on numbers that are exact in Real48 (integers, 0.5, 0.25, 0.125); the rates drawn as `n / 100.0` are compared to 1e-3.
mod support;
use domain::market::Market;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use domain::taxes::{charge_month_end, tax_rate_event, Bill, MonthEnd, TaxRate};
use support::{random_real_of, Draw, ScriptedRolls};

const ZERO: Real48 = Real48::ZERO;
const REAL_ZERO: Draw = Draw::Real(Real48::ZERO);

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}
fn exp_only(exp: u16) -> Real48 {
    Real48::from_regs(exp, 0, 0)
}
fn near(r: Real48, want: f64) {
    assert!(
        (r.to_f64() - want).abs() < 1e-3,
        "{} is not near {want}",
        r.to_f64()
    );
}

/// Player 1: money 1000, oil 100, BC 120, no land and no house. Income tax 2 %, house fee 0.25, land fee 0.125, land price 200,
/// oil usage 10.
fn state() -> StartState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player {
        money: int(1000),
        oil: int(100),
        rating: int(120),
        ..Player::default()
    };
    players[1] = players[0];
    StartState {
        player_count: 2,
        players,
        rates: Rates {
            house_fee: exp_only(0x7F),
            land_fee: exp_only(0x7E),
            income_tax: int(2),
            credit_percent: 0,
            lent_percent: 0,
            car_insurance_percent: 0,
            house_insurance_percent: 0,
        },
        market: Market {
            land_price: int(200),
            ..Market::default()
        },
        history: PriceHistory {
            land: [ZERO; 12],
            oil: [ZERO; 12],
        },
        oil_usage: int(10),
        game_speed_divisor: 2,
    }
}

fn month(n: u16) -> MonthEnd {
    MonthEnd {
        month_number: n,
        month: n,
        detective_hired: 0,
        detective_fee_due: ZERO,
    }
}

/// Runs the month end for player index `p` with the money snapshot `snap`; returns the bills and the new snapshot.
fn run(
    s: &mut StartState,
    p: usize,
    snap: i32,
    m: MonthEnd,
    script: &[Draw],
) -> (Vec<Bill>, Real48) {
    let mut snapshot = int(snap);
    let mut r = ScriptedRolls::new(script);
    let mut bills = Vec::new();
    charge_month_end(s, p, &mut snapshot, m, &mut r, &mut |bill| {
        bills.push(bill);
        Ok(())
    })
    .unwrap();
    r.finish();
    (bills, snapshot)
}

#[test]
fn month_number_zero_skips_everything() {
    // Rule 1: every charge set up to fire, an empty script (any draw fails), nothing changes.
    let mut s = state();
    s.market.house_value = int(4000);
    s.players[0].land = int(10);
    s.players[0].mafia_share_percent = 10;
    let before = s;
    let m = MonthEnd {
        month_number: 0,
        month: 12,
        detective_hired: 1,
        detective_fee_due: int(7),
    };
    let (bills, snapshot) = run(&mut s, 0, 500, m, &[]);
    assert!(bills.is_empty());
    assert_eq!(snapshot, int(500));
    assert_eq!(s.players[0].money, before.players[0].money);
    assert_eq!(s.players[0].oil, before.players[0].oil);
    assert_eq!(s.oil_usage, before.oil_usage);
    assert_eq!(
        (s.rates.house_fee, s.rates.land_fee),
        (before.rates.house_fee, before.rates.land_fee)
    );
}

#[test]
fn income_tax_and_mafia_share_come_from_profit() {
    // Rules 2, 5, 6, 10: profit 1000 - 500 = 500; tax 500 * 2 / 100 = 10; share 10 * 500 / 100 = 50; money 1000 - 60.
    let mut s = state();
    s.players[0].mafia_share_percent = 10;
    let (bills, snapshot) = run(&mut s, 0, 500, month(5), &[REAL_ZERO]);
    assert_eq!(bills, [Bill::IncomeTax(int(10)), Bill::MafiaShare(int(50))]);
    assert_eq!(s.players[0].money, int(940));
    assert_eq!(
        snapshot,
        int(1000),
        "rule 4: the snapshot is the money before this month's charges"
    );
}

#[test]
fn no_profit_no_tax_and_no_share() {
    // Rules 5, 6: a profit of 0 and a loss of 1000 charge nothing, even with a mafia percent.
    for snap in [1000, 2000] {
        let mut s = state();
        s.players[0].mafia_share_percent = 10;
        let (bills, snapshot) = run(&mut s, 0, snap, month(5), &[REAL_ZERO]);
        assert!(bills.is_empty(), "snapshot {snap}: {bills:?}");
        assert_eq!(s.players[0].money, int(1000));
        assert_eq!(snapshot, int(1000));
    }
}

#[test]
fn detective_fee_is_charged_only_when_hired_and_due() {
    // Rule 3, for player 2 (index 1): fee 7 with no profit gives 993; not hired, or a fee of 0.0, gives nothing.
    let hired = MonthEnd {
        month_number: 5,
        month: 5,
        detective_hired: 1,
        detective_fee_due: int(7),
    };
    let mut s = state();
    let (bills, snapshot) = run(&mut s, 1, 1000, hired, &[REAL_ZERO]);
    assert_eq!(bills, [Bill::DetectiveFee(int(7))]);
    assert_eq!(s.players[1].money, int(993));
    assert_eq!(s.players[0].money, int(1000), "player 1 is not charged");
    assert_eq!(snapshot, int(1000));
    for m in [
        MonthEnd {
            detective_hired: 0,
            ..hired
        },
        MonthEnd {
            detective_fee_due: ZERO,
            ..hired
        },
    ] {
        let mut s = state();
        let (bills, _) = run(&mut s, 1, 1000, m, &[REAL_ZERO]);
        assert!(bills.is_empty(), "{m:?}: {bills:?}");
        assert_eq!(s.players[1].money, int(1000));
    }
}

#[test]
fn house_bill_in_months_3_6_9_12_and_land_bill_in_4_8_12() {
    // Rules 8, 9: the fake fails on a draw the month must not make and on one it must make but does not.
    for n in 1..=12u16 {
        let mut s = state();
        s.market.house_value = int(4000);
        s.players[0].land = int(10);
        let mut script = vec![REAL_ZERO];
        let mut kinds = vec![];
        if n % 3 == 0 {
            script.push(Draw::Random { n: 15, value: 3 });
            kinds.push("house");
        }
        if n % 4 == 0 {
            script.push(Draw::Random { n: 7, value: 1 });
            kinds.push("land");
        }
        let (bills, _) = run(&mut s, 0, 1000, month(n), &script);
        let got: Vec<&str> = bills
            .iter()
            .map(|b| match b {
                Bill::House(_) => "house",
                Bill::Land(_) => "land",
                other => panic!("month {n}: {other:?}"),
            })
            .collect();
        assert_eq!(got, kinds, "month {n}");
    }
}

#[test]
fn no_house_and_no_land_give_no_bill_and_no_draw() {
    // Rules 8, 9: month 12 with house value 0.0 and land 0.0 makes only the oil draw.
    let mut s = state();
    let (bills, _) = run(&mut s, 0, 1000, month(12), &[REAL_ZERO]);
    assert!(bills.is_empty());
    assert_eq!(s.players[0].money, int(1000));
}

#[test]
fn bills_charge_the_old_rate_and_show_the_new_one() {
    // Rules 8, 9, 10 and fault 1. Charged: 4000 * 0.25 = 1000 and 10 * 200 * 0.125 = 250, so money 1000 - 1250 = -250.
    // Drawn: house (13 + 7) / 100 = 0.2, shown 0.2 * 4000 = 800; land (3 + 1) / 100 = 0.04, shown 10 * 0.04 * 200 = 80.
    let mut s = state();
    s.market.house_value = int(4000);
    s.players[0].land = int(10);
    let script = [
        REAL_ZERO,
        Draw::Random { n: 15, value: 13 },
        Draw::Random { n: 7, value: 3 },
    ];
    let (bills, _) = run(&mut s, 0, 1000, month(12), &script);
    assert_eq!(s.players[0].money, int(-250));
    near(s.rates.house_fee, 0.2);
    near(s.rates.land_fee, 0.04);
    match bills[..] {
        [Bill::House(h), Bill::Land(l)] => {
            near(h, 800.0);
            near(l, 80.0);
        }
        _ => panic!("{bills:?}"),
    }
}

#[test]
fn money_may_go_negative() {
    // Rule 10: 100 - 4000 * 0.25 = -900, and no error.
    let mut s = state();
    s.players[0].money = int(100);
    s.market.house_value = int(4000);
    run(
        &mut s,
        0,
        100,
        month(3),
        &[REAL_ZERO, Draw::Random { n: 15, value: 0 }],
    );
    assert_eq!(s.players[0].money, int(-900));
}

#[test]
fn oil_floors_at_zero() {
    // Rule 7: 5 - 10 is below 0.0 and becomes 0.0; 100 - 10 = 90.
    for (oil, left) in [(5, ZERO), (100, int(90))] {
        let mut s = state();
        s.players[0].oil = int(oil);
        run(&mut s, 0, 1000, month(5), &[REAL_ZERO]);
        assert_eq!(s.players[0].oil, left, "oil {oil}");
    }
}

#[test]
fn oil_usage_for_next_month() {
    // Rule 7: x = 120 / D, usage = x + RandomReal * x. With RandomReal 0.0 it is 60, 40 or 30; with 0.5 in month 5, 45.
    for n in 1..=12u16 {
        let d = match n {
            1 | 2 | 11 | 12 => 2,
            3 | 10 => 3,
            _ => 4,
        };
        let mut s = state();
        run(&mut s, 0, 1000, month(n), &[REAL_ZERO]);
        assert_eq!(s.oil_usage, int(120 / d), "month {n}");
    }
    let mut s = state();
    run(&mut s, 0, 1000, month(5), &[Draw::Real(exp_only(0x80))]);
    assert_eq!(s.oil_usage, int(45));
}

#[test]
fn no_mafia_percent_no_share_box() {
    // Rule 6 gate (PR-105 QUAL 4 A): percent 0 with profit 500 charges only the tax 10, so money 990.
    let mut s = state();
    let (bills, _) = run(&mut s, 0, 500, month(5), &[REAL_ZERO]);
    assert_eq!(bills, [Bill::IncomeTax(int(10))]);
    assert_eq!(s.players[0].money, int(990));
}

#[test]
fn detective_fee_and_income_tax_add_up() {
    // Rules 3, 5, 10 (PR-105 QUAL 4 B): fee 7 and tax 10 on profit 500 take money to 1000 - 17 = 983.
    let mut s = state();
    let hired = MonthEnd { month_number: 5, month: 5, detective_hired: 1, detective_fee_due: int(7) };
    let (bills, _) = run(&mut s, 0, 500, hired, &[REAL_ZERO]);
    assert_eq!(bills, [Bill::DetectiveFee(int(7)), Bill::IncomeTax(int(10))]);
    assert_eq!(s.players[0].money, int(983));
}

#[test]
fn oil_and_land_are_the_current_players() {
    // Rules 7, 9 (PR-105 QUAL 4 C, D), for player index 1 in month 4: land 10 at 0.125 * 200 charges 250, so money 750; oil
    // 100 - 10 = 90; usage 240 / 4 = 60 from player index 1's BC. Player index 0 (land 20, BC 120) is not touched.
    let mut s = state();
    s.players[0].land = int(20);
    s.players[1].land = int(10);
    s.players[1].rating = int(240);
    let (bills, _) = run(&mut s, 1, 1000, month(4), &[REAL_ZERO, Draw::Random { n: 7, value: 3 }]);
    assert_eq!(s.players[1].money, int(750));
    assert_eq!(s.players[1].oil, int(90));
    assert_eq!(s.oil_usage, int(60));
    assert_eq!((s.players[0].money, s.players[0].oil, s.players[0].land), (int(1000), int(100), int(20)));
    match bills[..] {
        [Bill::Land(l)] => near(l, 80.0), // 10 * 0.04 * 200
        _ => panic!("{bills:?}"),
    }
}

#[test]
fn land_bill_pins_both_groupings() {
    // Rule 9, KOM-127 F1: land 77, price 217, fee 3/100, new fee 7/100. Bytes from rtl_emu.py (1462:09A4 mul, 0998 sub, 0992 add):
    // charged (77*217)*0.03 = 89 29 5c 8f a2 7a, money 1000 - charged = 89 d7 a3 70 5d 79; shown (77*0.07)*217 = 8b c3 f5 28 34 12.
    // The other groupings give money 89 d6 .. (77*0.03*217) and shown 8b c2 .. (77*217*0.07).
    let mut s = state();
    s.players[0].land = int(77);
    s.market.land_price = int(217);
    s.rates.land_fee = Real48::from_bytes([0x7b, 0x29, 0x5c, 0x8f, 0xc2, 0x75]); // 3/100
    let (bills, _) = run(&mut s, 0, 1000, month(4), &[REAL_ZERO, Draw::Random { n: 7, value: 6 }]);
    assert_eq!(s.players[0].money.to_bytes(), [0x89, 0xd7, 0xa3, 0x70, 0x5d, 0x79]);
    assert_eq!(s.rates.land_fee.to_bytes(), [0x7d, 0xc3, 0xf5, 0x28, 0x5c, 0x0f]); // 7/100
    match bills[..] {
        [Bill::Land(l)] => assert_eq!(l.to_bytes(), [0x8b, 0xc3, 0xf5, 0x28, 0x34, 0x12]),
        _ => panic!("{bills:?}"),
    }
}

/// U = 0.002 (seed 0083126Fh), below the event's 0.005.
fn fires() -> Draw {
    Draw::Real(random_real_of(0x0083_126F))
}

/// KOM-166 case 3, fault 2: BC 6000 and U of seed 428F5C29h (0.26) make `Round(U * 1000 + 1)` 261, kept in a byte as 5.
#[test]
fn tax_rate_wraps_in_the_byte() {
    let mut rate = int(3);
    let script = [fires(), Draw::Real(random_real_of(0x428F_5C29))];
    assert_eq!(tax_rate_event(int(6000), 2, &mut rate, &mut ScriptedRolls::new(&script)).unwrap(), Some(TaxRate::New));
    assert_eq!(rate, int(5));
}

/// KOM-166 case 3: the same draws against a rate of 5 leave it unchanged (no box, the use case's part).
#[test]
fn tax_rate_unchanged() {
    let mut rate = int(5);
    let script = [fires(), Draw::Real(random_real_of(0x428F_5C29))];
    assert_eq!(tax_rate_event(int(6000), 2, &mut rate, &mut ScriptedRolls::new(&script)).unwrap(), Some(TaxRate::Unchanged));
    assert_eq!(rate, int(5));
}

/// Rule 11's grouping: BC 1234567/7 and U of seed F9E76E44h sit at a half, where `Round(U * (BC/6) + 1)` is 28695 (byte 23) and
/// `Round((U * BC)/6 + 1)` and `Round((U/6) * BC + 1)` are 28696 (byte 24), all through rtl_emu.
#[test]
fn tax_rate_groups_u_times_bc_over_six() {
    let mut rate = int(3);
    let bc = int(1_234_567).div(int(7)).unwrap();
    let script = [fires(), Draw::Real(random_real_of(0xF9E7_6E44))];
    assert_eq!(tax_rate_event(bc, 2, &mut rate, &mut ScriptedRolls::new(&script)).unwrap(), Some(TaxRate::New));
    assert_eq!(rate, int(23));
}

/// The event needs `month_number > 1` after its roll: one draw and nothing else; a missed roll is one draw too.
#[test]
fn tax_rate_needs_a_later_month() {
    let mut rate = int(3);
    assert_eq!(tax_rate_event(int(6000), 1, &mut rate, &mut ScriptedRolls::new(&[fires()])).unwrap(), None);
    let never = Draw::Real(random_real_of(0xFFFF_FFFF));
    assert_eq!(tax_rate_event(int(6000), 2, &mut rate, &mut ScriptedRolls::new(&[never])).unwrap(), None);
    assert_eq!(rate, int(3));
}
