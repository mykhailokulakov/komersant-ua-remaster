mod support;
use app::bankruptcy::Ports;
use app::high_scores::show_last_years_table;
use app::main_screen::{handle_key, HighScores, panel, tick, tick_with_note, Action, GameError, GameState, MonthEndOutcome, MonthEndStep, TickEnd};
use app::month_end::MonthEnd;
use domain::high_scores::ScoreTable;
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::market::Market;
use domain::money::Magnitude;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const BC: [u8; 6] = [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72];
fn half() -> Draw {
    Draw::Real(Real48::from_regs(0x80, 0, 0))
}

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn at(second: u8) -> Timestamp {
    Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second, hundredths: 0 }
}

fn game() -> GameState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: int(43375), land: int(84), oil: int(177), rating: Real48::from_bytes(BC), car: 5, house_rooms: 1, ..Player::default() };
    let hundred = int(100);
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates {
            house_fee: int(8).div(hundred).unwrap(),
            land_fee: int(4).div(hundred).unwrap(),
            income_tax: int(3),
            credit_percent: 9,
            lent_percent: 7,
            car_insurance_percent: 50,
            house_insurance_percent: 50,
        },
        market: Market { car_value: int(46029), house_value: int(6676), land_price: int(230), oil_price: int(16), ..Market::default() },
        history: PriceHistory { land: [230, 250, 210, 300, 280, 260, 240, 220, 200, 290, 270, 310].map(int), oil: [16, 20, 18, 25, 22, 19, 17, 21, 23, 24, 26, 28].map(int) },
        oil_usage: Real48::ZERO,
        game_speed_divisor: 2,
    };
    let mut turns = Turns::at_start(1);
    turns.money_snapshot = int(43375);
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 10, month: 3, year: 2000 };
    calendar.weekday = 1;
    calendar.year_number = 1;
    calendar.play_seconds[0] = 800;
    GameState { start, turns, calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

struct Run {
    end: TickEnd,
    views: Vec<View>,
    slept: Vec<u32>,
    waits: Vec<u32>,
    month_ends: Vec<Date>,
    end_time: Timestamp,
}

fn run(g: &mut GameState, start: Timestamp, keys: Vec<Entry>, draws: &[Draw]) -> Run {
    run_with(g, start, keys, draws, &FakeScores::new(vec![]))
}

fn run_with(g: &mut GameState, start: Timestamp, keys: Vec<Entry>, draws: &[Draw], scores: &FakeScores) -> Run {
    run_logged(g, start, keys, draws, scores, &mut NoLog)
}

fn run_logged(g: &mut GameState, start: Timestamp, keys: Vec<Entry>, draws: &[Draw], scores: &FakeScores, log: &mut dyn GameLog) -> Run {
    let mut presenter = FakePresenter::default();
    let clock = ScriptedClock::new(start);
    let mut input = FakeInput::timed(keys, &clock);
    let mut random = ScriptedRandom::new(draws);
    let mut month_end = Recorded { month_end: MonthEnd::new(scores), calls: vec![] };
    let mut slept = SleepLog { clock: clock.clone(), slept: vec![] };
    let mut ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut slept, random: &mut random, speaker: &mut FakeSpeaker::default(), log };
    let end = tick(g, &mut ports, &mut month_end).unwrap();
    input.assert_done();
    random.finish();
    scores.assert_done();
    Run { end, views: presenter.views, slept: slept.slept, waits: input.waits, month_ends: month_end.calls, end_time: clock.now() }
}

struct Recorded<'a> {
    month_end: MonthEnd<'a>,
    calls: Vec<Date>,
}
impl MonthEndStep for Recorded<'_> {
    fn run(&mut self, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        self.calls.push(g.calendar.date);
        self.month_end.run(g, p)
    }
}

fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

fn quiet_days(n: usize) -> Vec<Draw> {
    [vec![never(); 8], vec![Draw::Random { n: 5, value: 0 }], vec![never(); 7]].concat().repeat(n)
}

fn month_end_draws() -> Vec<Draw> {
    [vec![half(); 5], vec![never(); 2]].concat()
}

fn year_end_then(rest: &[Key]) -> Vec<Entry> {
    [Key::Enter, Key::Enter, Key::Enter, Key::Enter].iter().chain(rest).map(|&k| Entry::Key(k)).collect()
}

struct SleepLog {
    clock: ScriptedClock,
    slept: Vec<u32>,
}
impl Clock for SleepLog {
    fn now(&self) -> Timestamp {
        self.clock.now()
    }
    fn sleep(&mut self, ms: u32) {
        self.slept.push(ms);
        self.clock.sleep(ms);
    }
}

fn idle(ms: u32) -> Vec<Entry> {
    (0..ms / 20).map(|_| Entry::Timeout).collect()
}

fn keys(mut idle_first: Vec<Entry>, last: Key) -> Vec<Entry> {
    idle_first.push(Entry::Key(last));
    idle_first
}

fn ids(views: &[View]) -> Vec<&str> {
    flat_ids(views)
}

fn param(l: &Line) -> &Param {
    match l.0.as_slice() {
        [Piece::Msg(_, p)] if p.len() == 1 => &p[0],
        _ => panic!("{l:?} is not one row with one parameter"),
    }
}

fn text(l: &Line) -> &str {
    match param(l) {
        Param::Text(t) => t,
        p => panic!("{l:?} has {p:?}"),
    }
}

fn money_number(l: &Line) -> &str {
    match param(l) {
        Param::Money(m) => {
            assert!(m.unit() && matches!(m.magnitude(), Magnitude::Units { .. }), "{l:?}: {m:?}");
            m.number()
        }
        p => panic!("{l:?} has {p:?}"),
    }
}

fn panels(views: &[View]) -> Vec<&Panel> {
    views.iter().filter_map(|v| if let View::Panel(p) = v { Some(p) } else { None }).collect()
}

#[test]
fn days_pass_on_even_new_seconds_until_a_key() {
    let mut g = game();
    g.calendar.weekday = 6;
    let draws = [quiet_days(1), vec![never()], quiet_days(1)].concat();
    let r = run(&mut g, at(1), keys(idle(3000), Key::F(2)), &draws);
    assert_eq!(r.end, TickEnd::Key(Key::F(2)));
    assert_eq!((g.calendar.date.day_of_month, g.calendar.weekday, g.calendar.last_tick_second), (12, 1, 4));
    assert_eq!(ids(&r.views).iter().filter(|&&id| id == "str_0000_10e3").count(), 2, "one panel per day");
    assert_eq!(r.waits.len(), 151);
    assert!(r.waits.iter().all(|&w| w <= 20), "waits {:?}", r.waits);
}

#[test]
fn divisor_1_passes_odd_seconds() {
    let mut g = game();
    g.start.game_speed_divisor = 1;
    run(&mut g, at(3), vec![Entry::Key(Key::F(2))], &quiet_days(1));
    assert_eq!(g.calendar.date.day_of_month, 11);
}

#[test]
fn after_the_hospital_box_the_day_at_22_still_runs() {
    let mut g = game();
    g.calendar.last_tick_second = 10;
    g.calendar.hospital_days_left[0] = 1;
    let keys = vec![Entry::KeyAfter(10_950, Key::Enter), Entry::Timeout, Entry::Key(Key::F(2))];
    let r = run(&mut g, at(12), keys, &[vec![half()], quiet_days(2)].concat());
    assert_eq!((g.calendar.date.day_of_month, g.calendar.last_tick_second, g.calendar.hospital_days_left[0]), (12, 22, 0));
    assert_eq!(r.waits, vec![u32::MAX, 20, 20], "the box waits for its key; the tick waits 20 ms");
    assert_eq!((r.end_time.second, r.end_time.hundredths), (22, 97));
    assert_eq!(&ids(&r.views)[..2], ["str_0000_10bf", "str_0000_10cf"]);
    assert_eq!(money_number(&boxes(&r.views)[0].1), "   477");
    assert_eq!(g.start.players[0].money.to_f64(), 43375.0 - 477.125);
}

#[test]
fn hospital_days_count_down_without_a_bill() {
    let mut g = game();
    g.calendar.hospital_days_left[0] = 3;
    run(&mut g, at(2), vec![Entry::Key(Key::F(2))], &[]);
    assert_eq!((g.calendar.hospital_days_left[0], g.start.players[0].money), (2, int(43375)));
}

#[test]
fn no_daily_events_on_day_1_or_in_hospital() {
    let saves = |r: &Run| r.views.iter().filter(|v| matches!(v, View::SaveScreen | View::RestoreScreen)).count();
    let mut g = game();
    g.calendar.date.day_of_month = 31;
    g.calendar.month_number = 15;
    g.start.market.house_value = Real48::ZERO;
    let r = run_with(&mut g, at(2), vec![Entry::Key(Key::F(2))], &month_end_draws(), &FakeScores::new(vec![]));
    assert_eq!((g.calendar.date.day_of_month, saves(&r)), (1, 0));
    let mut g = game();
    g.calendar.hospital_days_left[0] = 3;
    assert_eq!(saves(&run(&mut g, at(2), vec![Entry::Key(Key::F(2))], &[])), 0);
    let mut g = game();
    g.calendar.date.day_of_month = 1;
    let r = run(&mut g, at(2), vec![Entry::Key(Key::F(2))], &quiet_days(1));
    assert_eq!((g.calendar.date.day_of_month, saves(&r)), (2, 2), "day 2 is the first day with events");
    let mut g = game();
    let r = run(&mut g, at(2), vec![Entry::Key(Key::F(2))], &quiet_days(1));
    let at_view = |want: &View| r.views.iter().position(|v| v == want).unwrap();
    assert!(at_view(&View::SaveScreen) < at_view(&View::RestoreScreen));
    assert!(matches!(r.views[at_view(&View::SaveScreen) - 1], View::Panel(_)), "the chain runs after the panel (rule 4.7)");
}

#[test]
fn each_day_computes_the_score() {
    let mut g = game();
    g.calendar.year_number = 0;
    g.calendar.play_seconds[0] = 0;
    g.start.players[0].rating = Real48::ZERO;
    run(&mut g, at(2), vec![Entry::Key(Key::F(2))], &quiet_days(1));
    assert_eq!((g.score, g.calendar.play_seconds[0], g.start.players[0].rating.to_bytes()), (206, 800, BC));
}

#[test]
fn home_toggles_2_and_1() {
    let mut g = game();
    assert_eq!(handle_key(Key::Home, &mut g), Action::Note(SPEED_HIGH_NOTE));
    assert_eq!(g.start.game_speed_divisor, 1);
    assert_eq!(handle_key(Key::Home, &mut g), Action::Note(SPEED_NORMAL_NOTE));
    assert_eq!(g.start.game_speed_divisor, 2);
}

#[test]
fn del_asks_for_the_sound_note() {
    let mut g = game();
    assert_eq!(handle_key(Key::Del, &mut g), Action::Note(SOUND_ON_NOTE));
    assert!(g.sound_on);
    assert_eq!(handle_key(Key::Del, &mut g), Action::Note(SOUND_OFF_NOTE));
    assert!(!g.sound_on);
}

struct TimedPresenter {
    clock: ScriptedClock,
    views: Vec<(Timestamp, View)>,
}
impl Presenter for TimedPresenter {
    fn show(&mut self, view: View) {
        self.views.push((self.clock.now(), view));
    }
}

fn run_noting(g: &mut GameState, start: Timestamp, since: Timestamp, keys: Vec<Entry>, draws: &[Draw]) -> (Vec<(Timestamp, View)>, Vec<u32>, Option<Timestamp>) {
    let clock = ScriptedClock::new(start);
    let mut presenter = TimedPresenter { clock: clock.clone(), views: vec![] };
    let mut input = FakeInput::timed(keys, &clock);
    let mut random = ScriptedRandom::new(draws);
    let scores = FakeScores::new(vec![]);
    let mut month_end = Recorded { month_end: MonthEnd::new(&scores), calls: vec![] };
    let mut slept = SleepLog { clock: clock.clone(), slept: vec![] };
    let mut ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut slept, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut NoLog };
    let mut note = Some(since);
    tick_with_note(g, &mut ports, &mut month_end, &mut note).unwrap();
    input.assert_done();
    random.finish();
    (presenter.views, slept.slept, note)
}

#[test]
fn a_note_ends_after_200_hundredths_without_sleeping() {
    let time = |second, hundredths| Timestamp { hundredths, ..at(second) };
    for (start, end, order) in [(time(1, 0), time(3, 0), ["day", "day", "end", "day"]), (time(1, 1), time(3, 1), ["day", "day", "end", "day"])] {
        let mut g = game();
        g.start.game_speed_divisor = 1;
        let (views, slept, note) = run_noting(&mut g, start, time(1, 0), keys(idle(2020), Key::F(2)), &quiet_days(3));
        let marks: Vec<_> = views.iter().filter_map(|(t, v)| match v {
            View::Panel(_) => Some(("day", None)),
            View::ToggleNoteEnd => Some(("end", Some(*t))),
            _ => None,
        }).collect();
        assert_eq!(marks.iter().map(|m| m.0).collect::<Vec<_>>(), order, "from {start:?}");
        assert_eq!(marks.iter().filter_map(|m| m.1).collect::<Vec<_>>(), vec![end], "from {start:?}");
        assert_eq!((slept, note), (vec![], None));
    }
}

#[test]
fn a_key_ends_the_note_before_it_returns() {
    let mut g = game();
    let (views, slept, note) = run_noting(&mut g, at(1), at(1), vec![Entry::Key(Key::F(2))], &[]);
    assert_eq!((views, slept, note), (vec![(at(1), View::ToggleNoteEnd)], vec![], None));
}

#[test]
fn q3_keys_cost_no_draw_and_no_game_time() {
    let mut g = game();
    let before = (g.calendar, g.turns, g.start.game_speed_divisor, g.sound_on);
    for key in [Key::Char('a'), Key::Char('x'), Key::Other(0xC8), Key::Other(0x01), Key::Other(0xD4)] {
        assert_eq!(handle_key(key, &mut g), Action::Nothing, "{key:?}");
        assert_eq!((g.calendar, g.turns, g.start.game_speed_divisor, g.sound_on), before, "{key:?}");
    }
    assert_eq!(handle_key(Key::F(1), &mut g), Action::Bank);
    assert_eq!(handle_key(Key::F(2), &mut g), Action::Market);
    assert_eq!(handle_key(Key::F(3), &mut g), Action::Exchange);
    assert_eq!(handle_key(Key::F(4), &mut g), Action::Property);
    assert_eq!(handle_key(Key::F(9), &mut g), Action::Secretary);
    assert_eq!(handle_key(Key::F(10), &mut g), Action::Pause);
    assert_eq!(handle_key(Key::Char('A'), &mut g), Action::Credits);
    assert_eq!(handle_key(Key::Esc, &mut g), Action::Quit);
}

#[test]
fn credit_due_below_zero_runs_bankruptcy_and_returns() {
    let mut g = game();
    let a = &mut g.accounts[0];
    a.credit_balance[2] = int(50000);
    a.credit_due_day[2] = 11;
    a.credit_total = int(50000);
    let keys = vec![Entry::Key(Key::Enter), Entry::Key(Key::Enter), Entry::Key(Key::Enter), Entry::Key(Key::F(2))];
    let r = run(&mut g, at(2), keys, &[Draw::Random { n: 2, value: 0 }]);
    assert_eq!(r.end, TickEnd::Key(Key::F(2)));
    assert_eq!(r.waits, vec![u32::MAX; 4], "the key after the bankruptcy is a blocking read");
    assert_eq!(ids(&r.views)[0], "str_0db6_45d2", "the first view is the bankruptcy box");
    assert!(!ids(&r.views).contains(&"str_0000_1106"), "no panel after the bankruptcy");
    assert_eq!(r.slept, vec![2, 2, 2000, 2], "three box clicks' Delay(2) (0DB6:0AB2-0AC4) and the car line's WaitSeconds(2)");
    assert_eq!((g.accounts[0].credit_due_day[2], g.accounts[0].credit_total), (0, Real48::ZERO));
}

#[test]
fn month_end_runs_before_the_maturities() {
    let mut g = game();
    g.calendar.date.day_of_month = 31;
    g.calendar.month_number = 15;
    g.start.market.house_value = Real48::ZERO;
    g.accounts[0].credit_balance[3] = int(100);
    g.accounts[0].credit_due_day[3] = 1;
    let r = run_with(&mut g, at(2), vec![Entry::Key(Key::F(2))], &month_end_draws(), &FakeScores::new(vec![]));
    assert_eq!(r.month_ends, vec![Date { day_of_month: 32, month: 3, year: 2000 }]);
    assert_eq!((g.accounts[0].credit_due_day[3], g.start.players[0].money), (0, int(43275)));
    assert_eq!(&ids(&r.views)[..2], ["str_0000_10e3", "ds_0574"], "the panel shows April");
    let mut g = game();
    g.calendar.date.day_of_month = 29;
    assert!(run(&mut g, at(2), vec![Entry::Key(Key::F(2))], &quiet_days(1)).month_ends.is_empty());
}

#[test]
fn poor_player_tip_follows_the_panel() {
    let mut g = game();
    g.start.players[0].money = int(500);
    let rr = Draw::Real(Real48::from_regs(0x7D, 0, 0));
    let r = run(&mut g, at(2), vec![Entry::Key(Key::Enter), Entry::Key(Key::F(2))], &[quiet_days(1), vec![rr, Draw::Random { n: 3, value: 1 }]].concat());
    let ids = ids(&r.views);
    let panel_end = ids.iter().position(|&id| id == "str_0000_11c5").unwrap();
    assert_eq!(ids[panel_end + 1], "str_0000_00ec");
    assert_eq!(r.end, TickEnd::Key(Key::F(2)));
}

#[test]
fn panel_fields_and_money_format() {
    let mut g = game();
    g.calendar.date = Date { day_of_month: 1, month: 1, year: 2000 };
    g.calendar.weekday = 6;
    let p = panel(&g).unwrap();
    let want_ids = [
        "str_0000_10e3", "ds_0568", "ds_0550", "str_0000_1106", "str_0000_1116", "str_0000_1126", "str_0000_1136", "str_0000_1146",
        "str_0000_116b", "str_0000_117a", "str_0000_118b", "str_0000_119f", "str_0000_11b3", "str_0000_11c5",
    ];
    assert_eq!(ids(&[View::Panel(p.clone())]), want_ids);
    assert_eq!((p.day, p.month, p.year, p.weekday, p.weekday_colour, p.blank_rows), (1, 1, 2000, 6, 4, false));
    let amounts: Vec<&str> = p.stats[..4].iter().map(money_number).collect();
    assert_eq!(amounts, [" 43375", "     0", "     0", "     0"]);
    assert_eq!(p.stats[4], Line::msg("str_0000_1146"), "the underline has no parameter");
    let texts: Vec<&str> = p.stats[5..].iter().map(text).collect();
    assert_eq!(texts, ["8.0%", "4.0%", "   9", "   7", " 3", "   15"]);
}

#[test]
fn panel_blanks_rows_on_every_seventh_day() {
    let mut g = game();
    g.calendar.date.day_of_month = 14;
    g.calendar.weekday = 2;
    let p = panel(&g).unwrap();
    assert_eq!((p.weekday_colour, p.blank_rows), (5, true));
    assert!(!panel(&GameState { calendar: Calendar { date: Date { day_of_month: 13, ..g.calendar.date }, ..g.calendar.clone() }, ..game() }).unwrap().blank_rows);
}

fn december(count: u8) -> GameState {
    let mut g = game();
    g.start.player_count = count;
    g.turns = Turns { current: 1, money_snapshot: g.start.players[0].money, ..Turns::at_start(count) };
    g.calendar.date = Date { day_of_month: 31, month: 12, year: 2000 };
    g.calendar.month_number = 24;
    g.start.market.house_value = Real48::ZERO;
    g.start.players[0].land = Real48::ZERO;
    g
}

#[test]
fn after_a_year_end_the_maturities_and_money_check_are_the_next_players() {
    let mut g = december(2);
    g.names.push("b".into());
    g.start.players[1] = Player { money: int(600), ..g.start.players[0] };
    g.accounts[1].credit_balance[0] = int(100);
    g.accounts[1].credit_due_day[0] = 1;
    let keys = year_end_then(&[Key::Enter, Key::F(2)]);
    let scores = FakeScores::new(vec![]);
    let draws = [&month_end_draws()[..1], &[Draw::Real(Real48::ZERO); 28], &month_end_draws()[1..], &[half()]].concat();
    let r = run_with(&mut g, at(2), keys, &draws, &scores);
    assert_eq!(g.high_scores.table, scores.saves.borrow()[0].1);
    assert_eq!(r.month_ends, vec![Date { day_of_month: 32, month: 12, year: 2000 }]);
    let turn_box = View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("b", "str_0db6_1475") };
    assert!(r.views.contains(&turn_box), "the turn box names player 2 first");
    assert_eq!((g.turns.current, g.calendar.date), (2, Date { day_of_month: 1, month: 1, year: 2000 }));
    assert_eq!((g.start.players[1].money, g.accounts[1].credit_due_day[0]), (int(500), 0));
    assert_eq!(g.start.players[0].money, int(43375));
    assert_eq!(g.turns.money_snapshot, int(600));
    assert_eq!(money_number(&panels(&r.views)[0].stats[0]), "   500");
}

#[test]
fn a_one_player_year_end_steps_the_year() {
    let mut g = december(1);
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    let keys = year_end_then(&[Key::F(2)]);
    run_with(&mut g, at(2), keys, &month_end_draws(), &scores);
    assert_eq!((g.calendar.date, g.calendar.year_number, g.turns.current), (Date { day_of_month: 1, month: 1, year: 2001 }, 2, 1));
    assert!(!g.turns.round_wrapped, "rule 16.6 clears the wrap");
}

#[test]
fn a_halt_at_the_year_end_ends_the_game() {
    let mut g = december(1);
    g.turns.out[0] = true;
    let keys = year_end_then(&[Key::Enter]);
    let r = run_with(&mut g, at(2), keys, &[half()], &FakeScores::new(vec![]));
    assert_eq!(r.end, TickEnd::GameOver);
    assert_eq!(ids(&r.views[r.views.len() - 1..]), ["str_0db6_143d", "str_0db6_1448"]);
}

#[test]
fn market_errors_keep_their_name() {
    use domain::market::MarketError;
    use domain::real48::Real48Error;
    assert_eq!(GameError::from(MarketError::ItemOutOfRange), GameError::ItemOutOfRange);
    assert_eq!(GameError::from(MarketError::Real48(Real48Error::DivZero)), GameError::Real48(Real48Error::DivZero));
}

#[test]
fn a_bankruptcy_after_the_year_end_is_drawn_over_the_main_screen() {
    let mut g = december(1);
    g.accounts[0].credit_balance[0] = int(50000);
    g.accounts[0].credit_due_day[0] = 1;
    g.accounts[0].credit_total = int(50000);
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    let keys = year_end_then(&[Key::Enter, Key::Enter, Key::Enter, Key::F(2)]);
    let r = run_with(&mut g, at(2), keys, &[month_end_draws(), vec![Draw::Random { n: 2, value: 0 }]].concat(), &scores);
    let at_view = |want: &dyn Fn(&View) -> bool| r.views.iter().position(|v| want(v)).unwrap();
    let last_bar = r.views.iter().rposition(|v| matches!(v, View::ChartBar { .. })).unwrap();
    let restore = at_view(&|v| *v == View::MainScreenRestore);
    let bankrupt = at_view(&|v| v.ids().first().is_some_and(|i| i.0 == "str_0db6_45d2"));
    assert!(last_bar < restore && restore < bankrupt, "bars at {last_bar}, restore at {restore}, bankruptcy box at {bankrupt}");
}

#[test]
fn digits_and_backspace_act_as_their_keys_in_the_main_loop() {
    let mut g = game();
    assert_eq!(handle_key(Key::Char('1'), &mut g), Action::Bank);
    let before = (g.calendar, g.turns, g.start.game_speed_divisor, g.sound_on);
    assert_eq!(handle_key(Key::Char('8'), &mut g), Action::HighScores);
    assert_eq!(handle_key(Key::Char('2'), &mut g), Action::Market);
    assert_eq!(handle_key(Key::Char('3'), &mut g), Action::Exchange);
    assert_eq!(handle_key(Key::Char('4'), &mut g), Action::Property, "4 is F4");
    assert_eq!(handle_key(Key::Char('9'), &mut g), Action::Secretary);
    assert_eq!(handle_key(Key::Char('0'), &mut g), Action::Pause, "0 is F10");
    for key in ['5', '6', '7'].map(Key::Char) {
        assert_eq!(handle_key(key, &mut g), Action::Nothing, "{key:?}");
        assert_eq!((g.calendar, g.turns, g.start.game_speed_divisor, g.sound_on), before, "{key:?}");
    }
}

#[test]
fn del_and_backspace_flip_sound_on() {
    let mut g = game();
    let before = (g.calendar, g.turns, g.start.game_speed_divisor);
    for (key, sound_on) in [(Key::Del, true), (Key::Del, false), (Key::Backspace, true), (Key::Backspace, false)] {
        let note = if sound_on { SOUND_ON_NOTE } else { SOUND_OFF_NOTE };
        assert_eq!(handle_key(key, &mut g), Action::Note(note), "{key:?}: the note of the new state");
        assert_eq!(g.sound_on, sound_on, "{key:?}");
        assert_eq!((g.calendar, g.turns, g.start.game_speed_divisor), before, "{key:?}");
    }
}

#[test]
fn a_restaurant_bankruptcy_in_the_chain_ends_a_one_player_game() {
    let mut g = game();
    g.start.players[0] = Player { money: int(1).div(int(2)).unwrap(), ..Player::default() };
    g.start.market.car_value = Real48::ZERO;
    g.start.market.house_value = Real48::ZERO;
    let tiny = Draw::Real(random_real_of(1));
    let draws = [never(), never(), never(), never(), never(), never(), never(), never(), never(), Draw::Random { n: 5, value: 0 }, never(), never(), never(), tiny, Draw::Random { n: 3, value: 0 }, never(), never(), Draw::Random { n: 2, value: 0 }, Draw::Random { n: 30, value: 0 }];
    let keys: Vec<Entry> = [Key::Char('1'), Key::Enter, Key::Enter, Key::Enter, Key::Enter, Key::Enter, Key::Enter].into_iter().map(Entry::Key).collect();
    let r = run(&mut g, at(2), keys, &draws);
    assert_eq!(r.end, TickEnd::GameOver);
    assert_eq!(g.start.players[0].rating, int(1));
    assert!(!r.views.contains(&View::RestoreScreen));
    let n = r.views.len();
    assert_eq!(ids(&r.views[..n - 3]).last(), Some(&"str_0db6_4761"), "the farewell box is the last box");
    assert!(matches!(r.views[n - 3..], [View::SaveScreen, View::HighScores { .. }, View::HighScoresClose]), "then the score table");
}

#[test]
fn after_a_bankruptcy_in_the_chain_the_money_check_is_the_next_players() {
    let mut g = game();
    g.start.player_count = 2;
    g.turns = Turns { player_count: 2, current: 1, ..g.turns };
    g.names = vec!["a".into(), "b".into()];
    g.start.players[0] = Player { money: int(1).div(int(2)).unwrap(), ..Player::default() };
    g.start.players[1] = Player { money: int(500), ..Player::default() };
    g.start.market.car_value = Real48::ZERO;
    g.start.market.house_value = Real48::ZERO;
    let tiny = Draw::Real(random_real_of(1));
    let draws = [never(), never(), never(), never(), never(), never(), never(), never(), never(), Draw::Random { n: 5, value: 0 }, never(), never(), never(), tiny, Draw::Random { n: 3, value: 0 }, never(), never(), Draw::Random { n: 2, value: 0 }, Draw::Random { n: 30, value: 0 }];
    let draws = [&draws[..], &[Draw::Real(Real48::ZERO); 24], &[never(); 5]].concat();
    let mut keys: Vec<Entry> = [Key::Char('1')].into_iter().chain([Key::Enter; 6]).map(Entry::Key).collect();
    keys.push(Entry::Key(Key::F(2)));
    let r = run(&mut g, at(2), keys, &draws);
    assert_eq!(r.end, TickEnd::Key(Key::F(2)));
    assert_eq!((g.turns.current, g.turns.out[0]), (2, true));
    assert_eq!(g.turns.money_snapshot, int(500));
}

#[test]
fn f8_after_a_bankruptcy_wrap_shows_the_loaded_table() {
    let mut g = game();
    g.start.player_count = 2;
    g.turns = Turns { player_count: 2, current: 2, ..g.turns };
    g.names = vec!["a".into(), "b".into()];
    g.start.players[0].rating = Real48::ZERO;
    g.start.players[1] = Player { money: int(-100000), land: int(1), ..Player::default() };
    g.start.market.car_value = Real48::ZERO;
    g.start.market.house_value = Real48::ZERO;
    g.calendar.hospital_days_left[1] = 3;
    let mut old = ScoreTable::empty();
    old.rows[0].name = "old".into();
    old.rows[0].score = 9;
    g.high_scores = HighScores { table: old, rank: 1, rank_table: 0, stale: false };
    let draws = [&[Draw::Random { n: 2, value: 0 }, Draw::Random { n: 30, value: 0 }][..], &[Draw::Real(Real48::ZERO); 24]].concat();
    let keys = [Key::Enter; 4].into_iter().chain([Key::F(8)]).map(Entry::Key).collect();
    let r = run(&mut g, at(2), keys, &draws);
    assert_eq!(r.end, TickEnd::Key(Key::F(8)));
    assert_eq!((g.turns.current, g.calendar.date.year, g.calendar.year_number, g.high_scores.stale), (1, 2001, 2, true));
    let mut z = ScoreTable::empty();
    z.rows[0].name = "z".into();
    z.rows[0].score = 7;
    let scores = FakeScores::new(vec![(1, Ok(z.clone()))]);
    let (mut presenter, mut clock) = (FakePresenter::default(), ScriptedClock::new(at(2)));
    let mut input = FakeInput::new(vec![Entry::Key(Key::Enter)]);
    let mut ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut ScriptedRandom::new(&[]), speaker: &mut FakeSpeaker::default(), log: &mut NoLog };
    show_last_years_table(&mut ports, &mut g, &scores).unwrap();
    input.assert_done();
    scores.assert_done();
    let View::HighScores { year, rows, highlight } = &presenter.views[1] else { panic!("{:?}", presenter.views) };
    assert_eq!((*year, rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>(), *highlight), (2001, vec![Line::name("z")], None));
    assert_eq!((g.high_scores.table.clone(), g.high_scores.rank_table, g.high_scores.stale), (z, 0, false));
}

#[test]
fn a_money_check_bankruptcy_waits_for_the_main_loops_key() {
    let mut g = game();
    g.start.players[0].money = int(-100);
    g.calendar.hospital_days_left[0] = 3;
    let keys = vec![Entry::Key(Key::Enter), Entry::Key(Key::Enter), Entry::Key(Key::Enter), Entry::Key(Key::F(2))];
    let r = run(&mut g, at(2), keys, &[Draw::Random { n: 2, value: 0 }]);
    assert_eq!(r.end, TickEnd::Key(Key::F(2)));
    assert_eq!(ids(&r.views).iter().filter(|i| **i == "str_0db6_45d2").count(), 1, "one bankruptcy");
    assert_eq!(r.waits, vec![u32::MAX; 4], "the key after the bankruptcy is a blocking read");
}

const CHECKS: [&str; 35] = [
    "E4", "E5", "E6", "E7", "E8/M2", "E8/M3", "E8/M4", "E8/M5", "E8/M6", "E9", "E10", "E11", "E12", "E13", "E14", "E15", "E16", "E17",
    "E18", "E19", "E20", "E21", "E22", "E23", "E24", "E25", "E26", "E27", "E28", "E29", "E30", "E31", "E32", "E33", "E34",
];

#[derive(Default)]
struct Notes(Vec<Note>);
impl GameLog for Notes {
    fn note(&mut self, n: Note) {
        match n {
            Note::Day { player, date } => {
                assert!((1..=5).contains(&player), "player {player}");
                assert!((1..=32).contains(&date.day_of_month) && (1..=13).contains(&date.month), "date {date:?}");
            }
            Note::Balances { player, .. } => assert!((1..=5).contains(&player), "player {player}"),
            Note::Check { label, .. } => assert!(CHECKS.contains(&label), "check {label}"),
            Note::MonthEnd | Note::YearEnd | Note::GameEnd(_) => {}
        }
        self.0.push(n);
    }
}

#[test]
#[should_panic(expected = "player 0")]
fn the_notes_fake_refuses_player_0() {
    Notes::default().note(Note::Balances { player: 0, money: int(0), debt: int(0), deposit: int(0), oil: int(0) });
}

#[test]
#[should_panic(expected = "player 6")]
fn the_notes_fake_refuses_a_day_of_player_6() {
    Notes::default().note(Note::Day { player: 6, date: Date { day_of_month: 1, month: 1, year: 2000 } });
}

#[test]
#[should_panic(expected = "date")]
fn the_notes_fake_refuses_month_14() {
    Notes::default().note(Note::Day { player: 1, date: Date { day_of_month: 1, month: 14, year: 2000 } });
}

#[test]
#[should_panic(expected = "check E3")]
fn the_notes_fake_refuses_a_label_outside_the_chain() {
    Notes::default().note(Note::Check { label: "E3", end: CheckEnd::Fell });
}

#[test]
#[should_panic(expected = "date")]
fn the_notes_fake_refuses_day_0() {
    Notes::default().note(Note::Day { player: 1, date: Date { day_of_month: 0, month: 1, year: 2000 } });
}

fn balances(g: &GameState) -> Note {
    let (pl, acc) = (&g.start.players[0], &g.accounts[0]);
    Note::Balances { player: 1, money: pl.money, debt: acc.credit_total, deposit: acc.lent_total, oil: pl.oil }
}

#[test]
fn a_quiet_day_notes_the_day_each_check_and_the_balances() {
    let mut g = game();
    let mut log = Notes::default();
    run_logged(&mut g, at(2), vec![Entry::Key(Key::F(2))], &quiet_days(1), &FakeScores::new(vec![]), &mut log);
    let day = Note::Day { player: 1, date: Date { day_of_month: 11, month: 3, year: 2000 } };
    let checks = CHECKS.iter().map(|&label| Note::Check { label, end: CheckEnd::Fell });
    let want: Vec<Note> = [day, balances(&g)].into_iter().chain(checks).chain([balances(&g)]).collect();
    assert_eq!(log.0, want);
}

#[test]
fn a_year_end_notes_the_month_end_then_the_year_end() {
    let mut g = december(1);
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    let mut log = Notes::default();
    run_logged(&mut g, at(2), year_end_then(&[Key::F(2)]), &month_end_draws(), &scores, &mut log);
    let day = Note::Day { player: 1, date: Date { day_of_month: 32, month: 12, year: 2000 } };
    assert_eq!(log.0, [day, Note::MonthEnd, Note::YearEnd, balances(&g), balances(&g)]);
}
