mod support;
use app::bankruptcy::Ports;
use app::main_screen::{tick, GameError, GameState, MonthEndOutcome, MonthEndStep, TickEnd};
use app::pause::pause;
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

fn game() -> GameState {
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: Real48::from_i32(43375), rating: Real48::from_i32(15), ..Player::default() };
    let z = Real48::ZERO;
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: z, land_fee: z, income_tax: z, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Default::default(),
        history: PriceHistory { land: [z; 12], oil: [z; 12] },
        oil_usage: z,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 10, month: 3, year: 2000 };
    calendar.year_number = 1;
    calendar.play_seconds[0] = 800;
    calendar.hospital_days_left[0] = 9;
    calendar.last_tick_second = 2;
    calendar.play_time_origin = 1000;
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

fn at(minute: u8, second: u8, hundredths: u8) -> Timestamp {
    Timestamp { year: 2000, month: 3, day: 10, hour: 12, minute, second, hundredths }
}

struct NoMonthEnd;
impl MonthEndStep for NoMonthEnd {
    fn run(&mut self, _: &mut GameState, _: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        panic!("no month end is due here")
    }
}

fn pause_then_tick(g: &mut GameState, start: Timestamp, pause_keys: Vec<Entry>, tick_keys: Vec<Entry>) -> (Vec<View>, Vec<View>, TickEnd) {
    let clock = ScriptedClock::new(start);
    let mut input = FakeInput::timed([pause_keys, tick_keys].concat(), &clock);
    let mut random = ScriptedRandom::new(&[]);
    let (mut paused, mut ticked) = (FakePresenter::default(), FakePresenter::default());
    let mut c = clock.clone();
    let mut ports = Ports { presenter: &mut paused, input: &mut input, clock: &mut c, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut NoLog };
    pause(g, &mut ports);
    ports.presenter = &mut ticked;
    let end = tick(g, &mut ports, &mut NoMonthEnd).unwrap();
    input.assert_done();
    random.finish();
    (paused.views, ticked.views, end)
}

fn idle(n: usize) -> Vec<Entry> {
    vec![Entry::Timeout; n]
}

fn panels(views: &[View]) -> usize {
    views.iter().filter(|v| matches!(v, View::Panel(_))).count()
}

#[test]
fn the_pause_counts_seconds_adds_them_to_the_origin_and_no_day_fires_in_its_last_second() {
    let mut g = game();
    let pause_keys = [idle(3), vec![Entry::KeyAfter(10, Key::Char('x'))]].concat();
    let tick_keys = [idle(100), vec![Entry::Key(Key::Esc)]].concat();
    let (paused, ticked, end) = pause_then_tick(&mut g, at(0, 3, 95), pause_keys, tick_keys);
    let secs: Vec<u16> = paused.iter().filter_map(|v| if let View::Pause { secs } = v { Some(*secs) } else { None }).collect();
    assert_eq!(secs, [1, 1, 1, 2], "one frame per pass, the count before each");
    assert!(matches!(paused.first(), Some(View::PauseBegin)) && matches!(paused.last(), Some(View::PauseEnd)), "{paused:?}");
    assert_eq!(g.calendar.play_time_origin, 1002);
    assert_eq!(end, TickEnd::Key(Key::Esc), "the tick reads the next key, not the one that ended the pause");
    assert_eq!(panels(&ticked), 1, "one day, at second 6, none in second 4");
    assert_eq!(g.calendar.date.day_of_month, 11);
    assert_eq!(g.calendar.last_tick_second, 6);
}

#[test]
fn a_pause_in_second_0_counts_nothing() {
    let mut g = game();
    let (paused, ticked, _) = pause_then_tick(&mut g, at(1, 0, 50), vec![Entry::KeyAfter(10, Key::F(10))], [idle(75), vec![Entry::Key(Key::Esc)]].concat());
    assert!(paused.iter().any(|v| matches!(v, View::Pause { secs: 0 })), "{paused:?}");
    assert_eq!(g.calendar.play_time_origin, 1000);
    assert_eq!(panels(&ticked), 1, "the day at 12:01:02");
}

#[test]
fn the_pause_views_list_their_texts() {
    assert_eq!(View::Pause { secs: 3 }.ids().iter().map(|id| id.0).collect::<Vec<_>>(), ["str_0000_5796", "str_0000_57ac"]);
    assert!(View::PauseBegin.ids().is_empty() && View::PauseEnd.ids().is_empty());
}
