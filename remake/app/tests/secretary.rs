//! KOM-245 (SC1): the secretary's report with the port fakes (`spec/turn-calendar.md` rule 28). Expected ids, sets, addresses
//! and forms come from the listing (0000:5294-5747), not from the code. Every run scripts its one key and no draw; the fakes
//! fail on a draw, a key left over or one missing.
mod support;
use app::bankruptcy::Ports;
use app::main_screen::GameState;
use app::ports::*;
use app::secretary::secretary_report;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::exchange::TradeTotals;
use domain::money::format_money;
use domain::real48::Real48;
use domain::start::{Birthday, Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

/// Two players, player 1 current, on 11 April 2000; birthdays 14 December and 3 May; `oil_usage` 7.
fn game() -> GameState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0].birthday = Birthday { month: 12, day: 14 };
    players[1].birthday = Birthday { month: 5, day: 3 };
    let z = Real48::ZERO;
    let start = StartState {
        player_count: 2,
        players,
        rates: Rates { house_fee: z, land_fee: z, income_tax: z, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Default::default(),
        history: PriceHistory { land: [z; 12], oil: [z; 12] },
        oil_usage: Real48::from_i32(7),
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 11, month: 4, year: 2000 };
    let turns = Turns { current: 1, ..Turns::at_start(2) };
    GameState { start, turns, calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into(), "b".into()], score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

/// One report, closed by `key`; returns the one view it shows. No draw is scripted, so any draw fails.
fn report_with(g: &GameState, key: Key) -> View {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(vec![Entry::Key(key)]);
    let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(&[]);
    let mut speaker = FakeSpeaker::default();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut NoLog };
    secretary_report(g, &mut p).unwrap();
    input.assert_done();
    random.finish();
    assert!(clock.slept.is_empty(), "no wait: {:?}", clock.slept);
    assert!(presenter.cues.is_empty());
    let [view] = <[View; 1]>::try_from(presenter.views).unwrap();
    view
}

fn report(g: &GameState) -> View {
    report_with(g, Key::Enter)
}

/// The catalogue ids of the reminder lines, line by line.
fn reminder_ids(view: &View) -> Vec<Vec<&'static str>> {
    let View::Secretary { reminders, .. } = view else { panic!("{view:?}") };
    reminders.iter().map(|l| l.ids().map(|id| id.0).collect()).collect()
}

/// The parameters of the reminder line that starts with `id`.
fn params(view: &View, id: &str) -> Vec<Param> {
    let View::Secretary { reminders, .. } = view else { panic!("{view:?}") };
    let line = reminders.iter().find(|l| l.ids().next().map(|i| i.0) == Some(id)).unwrap_or_else(|| panic!("no {id}"));
    line.0.iter().flat_map(|p| match p {
        Piece::Msg(_, ps) => ps.clone(),
        _ => vec![],
    }).collect()
}

const HEATING: [&str; 3] = ["str_0000_50e7", "str_0000_510b", "str_0000_511d"];
const NO_HEATING: [&str; 2] = ["str_0000_50e7", "str_0000_511d"];
const OIL: [&str; 2] = ["str_0000_5144", "str_0000_5151"];
const BIRTHDAY: [&str; 1] = ["str_0000_51c7"];

/// Rule 28.2 (a): «опалення будинку й » only in months 1, 2, 3, 10, 11 and 12 (the set at 0000:50EB is `0E 1C`).
#[test]
fn the_heating_words_show_in_months_1_to_3_and_10_to_12_only() {
    for month in 1..=12u16 {
        let mut g = game();
        g.calendar.date.month = month;
        let first = reminder_ids(&report(&g)).remove(0);
        let want: &[&str] = if [1, 2, 3, 10, 11, 12].contains(&month) { &HEATING } else { &NO_HEATING };
        assert_eq!(first, want, "month {month}");
    }
}

/// With no condition set the report has the two oil lines and the birthday only.
#[test]
fn with_no_condition_only_the_fixed_lines_show() {
    assert_eq!(reminder_ids(&report(&game())), vec![NO_HEATING.to_vec(), OIL.to_vec(), BIRTHDAY.to_vec()]);
}

/// Rule 28.2 (c) to (g), each under its own condition and in the listing's order.
#[test]
fn each_conditional_line_shows_under_its_condition_in_order() {
    let mut g = game();
    g.accounts[0].lent_due_day[3] = 5; // April, player 1
    g.accounts[0].credit_due_day[3] = 6;
    g.events.court_case_pending[0] = true;
    g.calendar.hospital_days_left[0] = 5;
    let all = vec![
        NO_HEATING.to_vec(),
        OIL.to_vec(),
        vec!["str_0000_515f", "str_0000_517a"],
        vec!["str_0000_5182", "str_0000_517a"],
        vec!["str_0000_519c"],
        BIRTHDAY.to_vec(),
        vec!["str_0000_51da", "str_0000_5217"],
    ];
    let view = report(&g);
    assert_eq!(reminder_ids(&view), all);
    assert_eq!(params(&view, "str_0000_515f"), vec![Param::Int(5)]);
    assert_eq!(params(&view, "str_0000_5182"), vec![Param::Int(6)]);
    for (k, clear) in [2usize, 3, 4, 6].into_iter().zip([
        (|g: &mut GameState| g.accounts[0].lent_due_day[3] = 0) as fn(&mut GameState),
        |g| g.accounts[0].credit_due_day[3] = 0,
        |g| g.events.court_case_pending[0] = false,
        |g| g.calendar.hospital_days_left[0] = 0,
    ]) {
        let mut h = game();
        h.accounts[0].lent_due_day[3] = 5;
        h.accounts[0].credit_due_day[3] = 6;
        h.events.court_case_pending[0] = true;
        h.calendar.hospital_days_left[0] = 5;
        clear(&mut h);
        let mut want = all.clone();
        want.remove(k);
        assert_eq!(reminder_ids(&report(&h)), want, "line {k} cleared");
    }
}

/// Rule 28.2 (c), (d): the due days are read at `[month, p]` (DS:437E and DS:43F6 + 10·month + 2·p). A day in May, or one of
/// player 2 while player 1 is current, shows no line; with player 2 current, player 2's April day shows.
#[test]
fn due_days_are_read_for_this_month_and_the_current_player() {
    let mut g = game();
    g.accounts[0].lent_due_day[4] = 5; // May, player 1
    g.accounts[0].credit_due_day[4] = 6;
    g.accounts[1].lent_due_day[3] = 7; // April, player 2
    g.accounts[1].credit_due_day[3] = 8;
    assert_eq!(reminder_ids(&report(&g)), vec![NO_HEATING.to_vec(), OIL.to_vec(), BIRTHDAY.to_vec()]);
    g.turns.current = 2;
    let view = report(&g);
    assert_eq!(params(&view, "str_0000_515f"), vec![Param::Int(7)]);
    assert_eq!(params(&view, "str_0000_5182"), vec![Param::Int(8)]);
    assert_eq!(params(&view, "str_0000_51c7"), vec![Param::Text("3-5".into())], "player 2's birthday, day then month");
}

/// Rule 28.2 (e), (g): court and sick days of the other player show nothing.
#[test]
fn court_and_sick_days_are_the_current_players() {
    let mut g = game();
    g.events.court_case_pending[1] = true;
    g.calendar.hospital_days_left[1] = 9;
    assert_eq!(reminder_ids(&report(&g)).len(), 3);
}

/// Rule 28.2 (g): the forms by the sets of 0000:550F-5577.
#[test]
fn the_sick_day_forms_follow_the_listings_sets() {
    for (days, form) in [(1, "str_0000_5206"), (2, "str_0000_520e"), (5, "str_0000_5217"), (21, "str_0000_5206"), (22, "str_0000_520e"), (25, "str_0000_5217"), (30, "str_0000_5217"), (31, "str_0000_5206")] {
        let mut g = game();
        g.calendar.hospital_days_left[0] = days;
        let view = report(&g);
        assert_eq!(reminder_ids(&view).last().unwrap(), &vec!["str_0000_51da", form], "{days} days");
        assert_eq!(params(&view, "str_0000_51da"), vec![Param::Int(i64::from(days))]);
    }
}

/// Rule 28.2 (b), (f): `oil_usage` as `Str(x:3:0)`, and the birthday as day, `-`, month.
#[test]
fn oil_usage_has_width_3_and_the_birthday_is_day_dash_month() {
    let mut g = game();
    let view = report(&g);
    assert_eq!(params(&view, "str_0000_5144"), vec![Param::Text("  7".into())]);
    assert_eq!(params(&view, "str_0000_51c7"), vec![Param::Text("14-12".into())]);
    g.start.oil_usage = Real48::from_i32(1234);
    assert_eq!(params(&report(&g), "str_0000_5144"), vec![Param::Text("1234".into())], "a width pads, never cuts");
}

/// Rule 28.2 (j), (k): the current player's totals (DS:0410, DS:044C, DS:0488 and DS:03F2, DS:042E, DS:046A + 6·p), bought and
/// sold without the money word, the result with it (`FormatMoney(x, 0)`, `(x, 1)`).
#[test]
fn the_table_rows_are_the_current_players_totals_without_and_with_the_word() {
    let n = Real48::from_i32;
    let mut g = game();
    g.exchange.totals[0] = TradeTotals { land_bought: n(1), oil_bought: n(2), land_sold: n(3), oil_sold: n(4), land_result: n(-5), oil_result: n(6) };
    g.exchange.totals[1] = TradeTotals { land_bought: n(10), oil_bought: n(20), land_sold: n(30), oil_sold: n(40), land_result: n(50), oil_result: n(60) };
    let plain = |x: i32| Param::Money(format_money(n(x), false).unwrap());
    let worded = |x: i32| Param::Money(format_money(n(x), true).unwrap());
    let View::Secretary { oil, land, .. } = report(&g) else { panic!() };
    assert_eq!(oil, [plain(2), plain(4), worded(6)]);
    assert_eq!(land, [plain(1), plain(3), worded(-5)]);
    g.turns.current = 2;
    let View::Secretary { oil, land, .. } = report(&g) else { panic!() };
    assert_eq!(oil, [plain(20), plain(40), worded(60)]);
    assert_eq!(land, [plain(10), plain(30), worded(50)]);
}

/// Rule 28.4: any key ends it, Esc too; the one key is the only read (the fake fails on a second).
#[test]
fn any_key_ends_the_report() {
    for key in [Key::Esc, Key::Char('9'), Key::F(9), Key::Other(0xC8)] {
        assert!(matches!(report_with(&game(), key), View::Secretary { .. }), "{key:?}");
    }
}
