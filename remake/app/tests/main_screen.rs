//! UC6 use case with the port fakes: KOM-106 test cases 1 to 7 through `tick`, `handle_key` and `panel` (`spec/turn-calendar.md`
//! rules 1 to 9, 12, 20; `spec/bank.md` 17, 18, 21, 24). Expected panel text is the stand's main screen after the first tick
//! (`spec/stand/runs/bank-seed-78563412-aligned/screens/07.txt`); other expected values are worked out by hand in each test.
mod support;
use app::bankruptcy::Ports;
use app::main_screen::{handle_key, panel, tick, tick_with_note, Action, GameError, GameState, MonthEndOutcome, MonthEndStep, TickEnd};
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

/// BC after the first tick of the seed-12345678h run (expect.tsv, DS:44DA): 15.159, printed «   15».
const BC: [u8; 6] = [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72];
/// `RandomReal` = 0.5 (seed 80000000h).
fn half() -> Draw {
    Draw::Real(Real48::from_regs(0x80, 0, 0))
}

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn at(second: u8) -> Timestamp {
    Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second, hundredths: 0 }
}

/// One player with the checklist S1 values, on Monday 10 March 2000 in his second year, divisor 2.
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
    // Monday, so the next days' chains are weekdays and E34 draws no casino chance (KOM-173)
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
    /// the clock when the tick returned
    end_time: Timestamp,
}

/// One `tick` with no month end on a clock that starts at `start` and moves only by the key waits and sleeps; every script must
/// be used up.
fn run(g: &mut GameState, start: Timestamp, keys: Vec<Entry>, draws: &[Draw]) -> Run {
    run_with(g, start, keys, draws, &FakeScores::new(vec![]))
}

/// As `run`, with UC7's real month end on `scores` (review r1 QUAL 1): a month end consumes the real keys and draws.
fn run_with(g: &mut GameState, start: Timestamp, keys: Vec<Entry>, draws: &[Draw], scores: &FakeScores) -> Run {
    run_logged(g, start, keys, draws, scores, &mut NoLog)
}

/// As `run_with`, with the notes going to `log`.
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

/// UC7's month end, with the date of each call recorded.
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

/// A `RandomReal` no roll fires on (seed FFFFFFFFh).
fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}

/// The daily events' draws on a day when nothing fires: the rolls of E6, E10, E11, E12, E14 to E17, E20's `Roll(5)`, E22, E23,
/// the invitation (E25), the parcel (E31), the phone call (E32), the ransom (E33) and the racetrack (E34) (E13 draws none with nothing lent, E18 none with a house, E19 none
/// with no visits, E21 none with oil, E24 none at `month_number` 3 or below, M2 to M6 none with every mafia flag 0, E26 and E27
/// none with no timer at 1, E28 to E30 none with oil and land at or below their gates), `n` days.
fn quiet_days(n: usize) -> Vec<Draw> {
    [vec![never(); 8], vec![Draw::Random { n: 5, value: 0 }], vec![never(); 7]].concat().repeat(n)
}

/// The draws of a month end with no bill: next month's oil usage (`taxes.md` 7), the four rate draws and the two rolls (rule 17).
fn month_end_draws() -> Vec<Draw> {
    [vec![half(); 5], vec![never(); 2]].concat()
}

/// The keys of a year end with `year_number > 0`: the oil and land charts, the greeting box and the score table (KOM-165), then
/// `rest`.
fn year_end_then(rest: &[Key]) -> Vec<Entry> {
    [Key::Enter, Key::Enter, Key::Enter, Key::Enter].iter().chain(rest).map(|&k| Entry::Key(k)).collect()
}

/// The scripted clock, with each sleep recorded.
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

/// `ms` of idle key waits of 20 ms each, the tick's slice.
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

/// The one parameter of a stat line.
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

/// The panels among `views`.
fn panels(views: &[View]) -> Vec<&Panel> {
    views.iter().filter_map(|v| if let View::Panel(p) = v { Some(p) } else { None }).collect()
}

/// KOM-106 cases 1 and 4 (rules 1, 2, 4.2): from 12:00:01, three idle seconds pass days at 2 and 4 only (3 is odd, and a second
/// counts once), Saturday then Sunday then Monday (weekday 8 becomes 1); the key ends the tick and is handed back. Every wait of
/// the tick is at most 20 ms (architecture § 5, F11 (a)).
#[test]
fn days_pass_on_even_new_seconds_until_a_key() {
    let mut g = game();
    g.calendar.weekday = 6;
    // Sunday's chain also draws E34's casino chance (KOM-173), Monday's does not
    let draws = [quiet_days(1), vec![never()], quiet_days(1)].concat();
    let r = run(&mut g, at(1), keys(idle(3000), Key::F(2)), &draws);
    assert_eq!(r.end, TickEnd::Key(Key::F(2)));
    assert_eq!((g.calendar.date.day_of_month, g.calendar.weekday, g.calendar.last_tick_second), (12, 1, 4));
    assert_eq!(ids(&r.views).iter().filter(|&&id| id == "str_0000_10e3").count(), 2, "one panel per day");
    assert_eq!(r.waits.len(), 151);
    assert!(r.waits.iter().all(|&w| w <= 20), "waits {:?}", r.waits);
}

/// Rule 2 with divisor 1 (after Home): an odd second passes a day too.
#[test]
fn divisor_1_passes_odd_seconds() {
    let mut g = game();
    g.start.game_speed_divisor = 1;
    run(&mut g, at(3), vec![Entry::Key(Key::F(2))], &quiet_days(1));
    assert_eq!(g.calendar.date.day_of_month, 11);
}

/// KOM-106 case 3 (rule 2) and rules 4.3, 4.4, 5, the review's case: with divisor 2 the hospital box opens on the day at
/// 12:00:12.00 and is closed at 12:00:22.95. The next clock reading, 20 ms later, is still in second 22, so the day at 22 runs:
/// two days in all, not six (no catch-up of 14 to 20), and not one (a long wait would read 23 first). The bill with nothing lent
/// and 43375 money: A = 43.375, amount = 0.5 * (20 * 43.375) + 43.375 = 477.125.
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

/// Rule 4.4: more days left only count down, with no bill and no draw.
#[test]
fn hospital_days_count_down_without_a_bill() {
    let mut g = game();
    g.calendar.hospital_days_left[0] = 3;
    run(&mut g, at(2), vec![Entry::Key(Key::F(2))], &[]);
    assert_eq!((g.calendar.hospital_days_left[0], g.start.players[0].money), (2, int(43375)));
}

/// KOM-162 case 1 (rule 4.8, 0000:1979-198C): no event draw and no screen save on day 1 of a month or while in hospital. On
/// 1 April only the month end draws; with 3 hospital days left nothing draws. A day out of hospital saves the screen, runs the
/// chain (two rolls) and restores it.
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

/// Rule 4.1 and `high-scores.md` 5: every day computes the score and the BC (the values of `domain/tests/high_scores.rs`).
#[test]
fn each_day_computes_the_score() {
    let mut g = game();
    g.calendar.year_number = 0;
    g.calendar.play_seconds[0] = 0;
    g.start.players[0].rating = Real48::ZERO;
    run(&mut g, at(2), vec![Entry::Key(Key::F(2))], &quiet_days(1));
    assert_eq!((g.score, g.calendar.play_seconds[0], g.start.players[0].rating.to_bytes()), (206, 800, BC));
}

/// KOM-106 case 2 (rule 3): Home toggles 2 and 1; R67: it asks for the note of the new speed, «висока» for 1 and «звичайна» for 2.
#[test]
fn home_toggles_2_and_1() {
    let mut g = game();
    assert_eq!(handle_key(Key::Home, &mut g), Action::Note(SPEED_HIGH_NOTE));
    assert_eq!(g.start.game_speed_divisor, 1);
    assert_eq!(handle_key(Key::Home, &mut g), Action::Note(SPEED_NORMAL_NOTE));
    assert_eq!(g.start.game_speed_divisor, 2);
}

/// R67: Del asks for the note of the new sound state.
#[test]
fn del_asks_for_the_sound_note() {
    let mut g = game();
    assert_eq!(handle_key(Key::Del, &mut g), Action::Note(SOUND_ON_NOTE));
    assert!(g.sound_on);
    assert_eq!(handle_key(Key::Del, &mut g), Action::Note(SOUND_OFF_NOTE));
    assert!(!g.sound_on);
}

/// A presenter that keeps the clock reading at each view.
struct TimedPresenter {
    clock: ScriptedClock,
    views: Vec<(Timestamp, View)>,
}
impl Presenter for TimedPresenter {
    fn show(&mut self, view: View) {
        self.views.push((self.clock.now(), view));
    }
    fn cue(&mut self, _: SoundCue) {}
}

/// One `tick_with_note` with no month end on a clock from `start`, a note shown at `since`; returns the views with their times,
/// the sleeps and the note left.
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

/// R67: a note shown at 12:00:01.00 ends at the first clock reading 200 hundredths later. Read from 01.00 every 20 ms, that is
/// 03.00, before that second's day; read from 01.01, 02.99 is 199 hundredths and the end comes at 03.01. Divisor 1, a day at
/// seconds 1, 2 and 3 (the days go on while the note shows); nothing sleeps, so the note costs no game time.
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

/// R67: a key read while the note shows ends it before the key is returned, so `save_main` never copies it.
#[test]
fn a_key_ends_the_note_before_it_returns() {
    let mut g = game();
    let (views, slept, note) = run_noting(&mut g, at(1), at(1), vec![Entry::Key(Key::F(2))], &[]);
    assert_eq!((views, slept, note), (vec![(at(1), View::ToggleNoteEnd)], vec![], None));
}

/// KOM-106 case 7 (rule 12, R26): `a` changes nothing (F8 and Del are KOM-165's, F2 KOM-243's, F3 KOM-244's, F4 KOM-252's, F9 KOM-245's, F10 KOM-246's, `A` KOM-247's). `handle_key` holds no port, so it can
/// make no draw, read no key and pass no time; F1 and Esc go to the bank and the quit box.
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

/// KOM-106 case 5 (rule 4.6, bank 17, rule 6): a credit of 50000 due on the 11th leaves -6625. `Bankruptcy` sells the car and
/// avoids the collapse; the tick returns at once (no panel, no step-4.9 draw) with the main loop's key, read after `Bankruptcy`
/// by a blocking wait (0000:14F3 → 0000:5B6C, KOM-171 Q2), not by the tick's 20 ms poll: four unlimited waits, three boxes and
/// that key.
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

/// Rule 7 and 4.5, then 4.6: 31 March becomes 32 March, the month end runs, and the maturities test 1 April: the April credit due
/// on the 1st is paid. The 30th is no month end.
#[test]
fn month_end_runs_before_the_maturities() {
    let mut g = game();
    g.calendar.date.day_of_month = 31;
    g.calendar.month_number = 15;
    g.start.market.house_value = Real48::ZERO; // no house bill in March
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

/// Rule 4.9 after the panel: money below 1000.0 draws one `RandomReal`; 0.0625 is below 0.1, so `Random(3)` picks the wish and
/// the tip box (with its key) follows the panel.
#[test]
fn poor_player_tip_follows_the_panel() {
    let mut g = game();
    g.start.players[0].money = int(500);
    let rr = Draw::Real(Real48::from_regs(0x7D, 0, 0)); // 0.0625, seed 10000000h
    let r = run(&mut g, at(2), vec![Entry::Key(Key::Enter), Entry::Key(Key::F(2))], &[quiet_days(1), vec![rr, Draw::Random { n: 3, value: 1 }]].concat());
    let ids = ids(&r.views);
    let panel_end = ids.iter().position(|&id| id == "str_0000_11c5").unwrap();
    assert_eq!(ids[panel_end + 1], "str_0000_00ec");
    assert_eq!(r.end, TickEnd::Key(Key::F(2)));
}

/// KOM-106 case 6 (rule 8, bank 21, 24): the panel after the first tick of the seed run, field by field as `screens/07.txt` shows
/// it: «Сегодня : 1-Jan-2000», «Суббота», 43375 and three zeros in money format, 8.0% and 4.0%, 9, 7, 3, «BC:   15».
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
    // the date and the weekday's colour are typed fields, never a parameter (KOM-131 F3); Saturday is colour 4 (0000:16BE-16CF)
    assert_eq!((p.day, p.month, p.year, p.weekday, p.weekday_colour, p.blank_rows), (1, 1, 2000, 6, 4, false));
    let amounts: Vec<&str> = p.stats[..4].iter().map(money_number).collect();
    assert_eq!(amounts, [" 43375", "     0", "     0", "     0"]);
    assert_eq!(p.stats[4], Line::msg("str_0000_1146"), "the underline has no parameter");
    let texts: Vec<&str> = p.stats[5..].iter().map(text).collect();
    assert_eq!(texts, ["8.0%", "4.0%", "   9", "   7", " 3", "   15"]);
}

/// Rule 8: a weekday is colour 5; when the day divides by 7, rows 3 to 6 are blanked before the money lines.
#[test]
fn panel_blanks_rows_on_every_seventh_day() {
    let mut g = game();
    g.calendar.date.day_of_month = 14;
    g.calendar.weekday = 2;
    let p = panel(&g).unwrap();
    assert_eq!((p.weekday_colour, p.blank_rows), (5, true));
    assert!(!panel(&GameState { calendar: Calendar { date: Date { day_of_month: 13, ..g.calendar.date }, ..g.calendar.clone() }, ..game() }).unwrap().blank_rows);
}

/// 31 December 2000 for player 1 of `count`, in his second year, with no bill at the month end (no house value, no land, no profit).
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

/// Rules 16.4 and 16.6 through the month end, then 4.6 to 4.9 for the new current player (0000:1380 re-reads DS:4695). Two
/// players, player 1 on 31 December 2000: the year end passes the turn to player 2 without a wrap, so the year stays, and shows the
/// turn box with its key. Player 2's January credit due on the 1st is paid from his money, his panel is drawn, and his money below
/// 1000.0 draws the 4.9 `RandomReal`.
#[test]
fn after_a_year_end_the_maturities_and_money_check_are_the_next_players() {
    let mut g = december(2);
    g.names.push("b".into());
    g.start.players[1] = Player { money: int(600), ..g.start.players[0] };
    g.accounts[1].credit_balance[0] = int(100);
    g.accounts[1].credit_due_day[0] = 1;
    let keys = year_end_then(&[Key::Enter, Key::F(2)]);
    // no wrap, so the load after the turn passes reads back table 0 as the year end wrote it (KOM-175), not a script
    let scores = FakeScores::new(vec![]);
    let r = run_with(&mut g, at(2), keys, &[month_end_draws(), vec![half()]].concat(), &scores);
    assert_eq!(g.high_scores.table, scores.saves.borrow()[0].1);
    assert_eq!(r.month_ends, vec![Date { day_of_month: 32, month: 12, year: 2000 }]);
    let turn_box = View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("b", "str_0db6_1475") };
    assert!(r.views.contains(&turn_box), "the turn box names player 2 first");
    assert_eq!((g.turns.current, g.calendar.date), (2, Date { day_of_month: 1, month: 1, year: 2000 }));
    assert_eq!((g.start.players[1].money, g.accounts[1].credit_due_day[0]), (int(500), 0));
    assert_eq!(g.start.players[0].money, int(43375));
    assert_eq!(money_number(&panels(&r.views)[0].stats[0]), "   500");
}

/// Rule 16.6 with one player: `NextPlayer` wraps to himself, so 32 December 2000 becomes 1 January 2001 (`year_number` 2), and the
/// wrap is cleared.
#[test]
fn a_one_player_year_end_steps_the_year() {
    let mut g = december(1);
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    let keys = year_end_then(&[Key::F(2)]);
    run_with(&mut g, at(2), keys, &month_end_draws(), &scores);
    assert_eq!((g.calendar.date, g.calendar.year_number, g.turns.current), (Date { day_of_month: 1, month: 1, year: 2001 }, 2, 1));
    assert!(!g.turns.round_wrapped, "rule 16.6 clears the wrap (KOM-130 plant P7)");
}

/// Rule 18.1 at a year end (review r1 QUAL 2): if `NextPlayer` found every player out, the tick ends the game as after a
/// bankruptcy, with no maturity, panel or money check after it.
#[test]
fn a_halt_at_the_year_end_ends_the_game() {
    let mut g = december(1);
    g.turns.out[0] = true;
    let keys = year_end_then(&[Key::Enter]);
    let r = run_with(&mut g, at(2), keys, &[half()], &FakeScores::new(vec![]));
    assert_eq!(r.end, TickEnd::GameOver);
    assert_eq!(ids(&r.views[r.views.len() - 1..]), ["str_0db6_143d", "str_0db6_1448"]);
}

/// Review r1 QUAL 2: a market error keeps its own name, and a Real48 one stays a Real48 run-time error.
#[test]
fn market_errors_keep_their_name() {
    use domain::market::MarketError;
    use domain::real48::Real48Error;
    assert_eq!(GameError::from(MarketError::ItemOutOfRange), GameError::ItemOutOfRange);
    assert_eq!(GameError::from(MarketError::Real48(Real48Error::DivZero)), GameError::Real48(Real48Error::DivZero));
}

/// PR-110b SPEC 3: a credit due on 1 January runs the bankruptcy right after the year end (rule 4.6). Its windows come after
/// NewYearScreen has put the main screen back (0AB6:1A3C), so none is drawn over a chart.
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

/// R36: each digit does what its F-key does in the main loop's table: 1 is the bank, 2 the market, 3 the exchange, 8 the score table, the others change
/// nothing, as their F-keys do today (R26). ⌫ is Del (KOM-165 case 6).
#[test]
fn digits_and_backspace_act_as_their_keys_in_the_main_loop() {
    let mut g = game();
    assert_eq!(handle_key(Key::Char('1'), &mut g), Action::Bank);
    let before = (g.calendar, g.turns, g.start.game_speed_divisor, g.sound_on);
    assert_eq!(handle_key(Key::Char('8'), &mut g), Action::HighScores);
    assert_eq!(handle_key(Key::Char('2'), &mut g), Action::Market);
    assert_eq!(handle_key(Key::Char('3'), &mut g), Action::Exchange);
    assert_eq!(handle_key(Key::Char('4'), &mut g), Action::Property, "4 is F4 (R36), KOM-252");
    assert_eq!(handle_key(Key::Char('9'), &mut g), Action::Secretary);
    assert_eq!(handle_key(Key::Char('0'), &mut g), Action::Pause, "0 is F10 (R36), KOM-246");
    for key in ['5', '6', '7'].map(Key::Char) {
        assert_eq!(handle_key(key, &mut g), Action::Nothing, "{key:?}");
        assert_eq!((g.calendar, g.turns, g.start.game_speed_divisor, g.sound_on), before, "{key:?}");
    }
}

/// KOM-165 case 6 (rule 12, 0000:5BBA-5BCB; R36): Del and ⌫ flip `sound_on` each time, and change nothing else. `handle_key`
/// holds no port, so the toggle makes no draw, reads no key and passes no game time; it only names its note (R67).
#[test]
fn del_and_backspace_flip_sound_on() {
    let mut g = game();
    let before = (g.calendar, g.turns, g.start.game_speed_divisor);
    for (key, sound_on) in [(Key::Del, true), (Key::Del, false), (Key::Backspace, true), (Key::Backspace, false)] {
        let note = if sound_on { SOUND_ON_NOTE } else { SOUND_OFF_NOTE };
        assert_eq!(handle_key(key, &mut g), Action::Note(note), "{key:?}: the note of the new state (R67)");
        assert_eq!(g.sound_on, sound_on, "{key:?}");
        assert_eq!((g.calendar, g.turns, g.start.game_speed_divisor), before, "{key:?}");
    }
}

/// KOM-171 case 7 (`restaurant.md` R7) at the tick: the only player has 0.5 and nothing else, so `ComputeScore` makes his BC 1
/// (wealth below 1.0) and the bill, `0.25 * 10.0 * U + 0.25`, leaves him below 0. The invitation (E25) takes him to the restaurant,
/// `Bankruptcy` runs inside the chain, there is nothing to sell, and the game ends there. With no house and no oil, E18 and E21
/// draw their chances before it, and E20 its `Roll(5)`. The tick returns `GameOver` at once: no
/// screen restore, no step-4.9 money check, and no key read after the one-player score table that follows the farewell box.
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

/// KOM-171 Q2 (0000:19D4): after the chain MAIN reads the current player again. Player 1 (0.5, BC 1) accepts the invitation,
/// the bill bankrupts him and he leaves; the chain goes on for player 2 (E31's, E32's, E33's and E34's `U`), and step 4.9's money check is then player 2's: 500 is below 1000, so it draws its `U`
/// (no tip), and the tick waits for the main loop's key. Checking player 1's money again would run a second bankruptcy.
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
    let draws = [never(), never(), never(), never(), never(), never(), never(), never(), never(), Draw::Random { n: 5, value: 0 }, never(), never(), never(), tiny, Draw::Random { n: 3, value: 0 }, never(), never(), Draw::Random { n: 2, value: 0 }, Draw::Random { n: 30, value: 0 }, never(), never(), never(), never(), never()];
    let mut keys: Vec<Entry> = [Key::Char('1')].into_iter().chain([Key::Enter; 6]).map(Entry::Key).collect();
    keys.push(Entry::Key(Key::F(2)));
    let r = run(&mut g, at(2), keys, &draws);
    assert_eq!(r.end, TickEnd::Key(Key::F(2)));
    assert_eq!((g.turns.current, g.turns.out[0]), (2, true));
}

/// KOM-171 QUAL 1, step 4.9 (0000:19F5-1A01, rule 6): money below 0 at the money check runs `Bankruptcy` (here the car sale
/// avoids the collapse), then the main loop's key is read by a blocking wait (0000:1A51 → 0000:5B6C), not by the tick's 20 ms
/// poll. In hospital (3 days left) the chain does not run and there is no bill.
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

/// The chain's checks in listing order, by their `spec/events.md` numbers (E4 to E34; E8's five are `spec/mafia.md` M2 to M6).
const CHECKS: [&str; 35] = [
    "E4", "E5", "E6", "E7", "E8/M2", "E8/M3", "E8/M4", "E8/M5", "E8/M6", "E9", "E10", "E11", "E12", "E13", "E14", "E15", "E16", "E17",
    "E18", "E19", "E20", "E21", "E22", "E23", "E24", "E25", "E26", "E27", "E28", "E29", "E30", "E31", "E32", "E33", "E34",
];

/// The debug log's notes (KOM-263). It refuses what the use cases can never send (R28): a player outside 1 to 5, a day outside
/// 1 to 32 or a month outside 1 to 13 (the month end sees day 32 and month 13), and a check label that is not one of `CHECKS`.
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

/// KOM-263: a quiet day notes the day, the balances after the day's charges, each of the 35 checks in order (each falls through),
/// and the balances after the chain.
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

/// KOM-263: a year end notes the month end and the year end, inside the day that crosses it, before its balances.
#[test]
fn a_year_end_notes_the_month_end_then_the_year_end() {
    let mut g = december(1);
    let scores = FakeScores::new(vec![(1, Ok(ScoreTable::empty()))]);
    let mut log = Notes::default();
    run_logged(&mut g, at(2), year_end_then(&[Key::F(2)]), &month_end_draws(), &scores, &mut log);
    let day = Note::Day { player: 1, date: Date { day_of_month: 32, month: 12, year: 2000 } };
    assert_eq!(log.0, [day, Note::MonthEnd, Note::YearEnd, balances(&g), balances(&g)]);
}
