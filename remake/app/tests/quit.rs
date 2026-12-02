//! UC9 use case with the port fakes: KOM-109 test cases 1 to 4 through `quit` (`spec/turn-calendar.md` rule 19,
//! `spec/intro-credits.md` rule 17 up to the display under R26). Every run uses a `ScriptedRandom` with no draws, which fails on
//! any draw (test case 4), and uses up its `FakeInput`.
mod support;
use app::bankruptcy::Ports;
use app::main_screen::GameState;
use app::ports::*;
use app::quit::{normal_end, quit, QuitEnd};
use domain::high_scores::ScoreTable;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::market::Market;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const NAMES: [&str; 3] = ["a", "b", "c"];
const MARCH_9: Date = Date { day_of_month: 9, month: 3, year: 2000 };

/// `count` players, player `current` to move, on 9 March 2000; player `p` has `100 * p` in money.
fn game(count: u8, current: u8) -> GameState {
    let zero = Real48::ZERO;
    let mut players = [Player::default(); MAX_PLAYERS];
    players.iter_mut().zip(1..).for_each(|(pl, p)| pl.money = Real48::from_i32(100 * p));
    let start = StartState {
        player_count: count,
        players,
        rates: Rates { house_fee: zero, land_fee: zero, income_tax: zero, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Market::default(),
        history: PriceHistory { land: [zero; 12], oil: [zero; 12] },
        oil_usage: zero,
        game_speed_divisor: 2,
    };
    let turns = Turns { current, round_wrapped: false, ..Turns::at_start(count) };
    let mut calendar = Calendar::at_start();
    calendar.date = MARCH_9;
    let names = NAMES[..usize::from(count)].iter().map(|n| n.to_string()).collect();
    GameState { start, turns, calendar, accounts: [Accounts::default(); MAX_PLAYERS], names, score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

/// Runs `quit` with `keys` as the box keys; returns the outcome and the views shown.
fn run(g: &mut GameState, keys: &[Key]) -> (QuitEnd, Vec<View>) {
    let mut input = FakeInput::new(keys.iter().map(|&k| Entry::Key(k)).collect());
    let mut presenter = FakePresenter::default();
    let mut clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(&[]);
    let end = {
        let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
        quit(g, &mut p)
    };
    input.assert_done();
    (end, presenter.views)
}

fn ids(views: &[View]) -> Vec<&str> {
    flat_ids(views)
}

/// Test case 1: the box «Коммерсантъ» / <name> «, Вы действительно хотите выйти [1 - Да]?» (0000:5C2B-5C57) names the
/// current player.
#[test]
fn the_box_carries_the_name() {
    let (_, views) = run(&mut game(2, 2), &[Key::Enter]);
    // the name first, as `s100 + ', Вы действительно…'` builds it (0000:5C2B-5C5C)
    assert_eq!(views, [View::MessageBox { title: Line::msg("str_0000_5a5a"), text: Line::named("b", "str_0000_5a66") }]);
}

/// Test case 2: `1`, and `Y` (`set_5a90` at 0000:5A90 holds 31h and 59h), confirm. The one player is out on 1 January of the
/// same year, `NextPlayer` changes nothing because `quit_flag` is set (0DB6:14DE-14E5), and the main loop ends (0000:5CC7).
#[test]
fn one_and_capital_y_end_the_game() {
    for key in [Key::Char('1'), Key::Char('Y')] {
        let mut g = game(1, 1);
        let (end, views) = run(&mut g, &[key]);
        assert_eq!(end, QuitEnd::GameOver, "{key:?}");
        assert_eq!(ids(&views), ["str_0000_5a5a", "str_0000_5a66"], "{key:?}: no other box");
        assert_eq!((g.turns.out[0], g.turns.current, g.turns.quit_flag), (true, 1, true), "{key:?}");
        assert_eq!(g.calendar.date, Date { day_of_month: 1, month: 1, year: 2000 }, "{key:?}");
    }
}

/// Test case 3: any other key, lowercase `y` included, clears `quit_flag` (0000:5C75), and nothing else changes.
#[test]
fn any_other_key_clears_quit_flag_and_play_goes_on() {
    for key in [Key::Char('y'), Key::Char('2'), Key::Char('N'), Key::Esc, Key::Enter, Key::F(1)] {
        let mut g = game(2, 1);
        let turns = g.turns;
        let (end, views) = run(&mut g, &[key]);
        assert_eq!(end, QuitEnd::PlayOn, "{key:?}");
        assert_eq!(views.len(), 1, "{key:?}: only the quit box");
        assert_eq!((g.turns, g.calendar.date), (Turns { quit_flag: false, ..turns }, MARCH_9), "{key:?}");
    }
}

/// Rule 19 with two players: player 2 confirms, `NextPlayer` (0000:5C9D) moves to player 1, shows «a, теперь Ваша очередь»
/// and reads its key, and the lower index adds a year (0000:5CA5-5CAB). `quit_flag` is cleared by `NextPlayer` (0DB6:1505),
/// so play goes on.
#[test]
fn a_quit_passes_the_turn_with_its_box() {
    let mut g = game(2, 2);
    let (end, views) = run(&mut g, &[Key::Char('1'), Key::Enter]);
    assert_eq!(end, QuitEnd::PlayOn);
    assert_eq!(views[1..], [View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("a", "str_0db6_1475") }]);
    assert_eq!((g.turns.out[1], g.turns.current, g.turns.quit_flag), (true, 1, false));
    assert_eq!(g.turns.money_snapshot, Real48::from_i32(100));
    assert_eq!(g.calendar.date, Date { day_of_month: 1, month: 1, year: 2001 });
}

/// Rule 19: player 1 of 2 confirms; the turn goes up to player 2, so the year stays.
#[test]
fn a_quit_without_a_wrap_keeps_the_year() {
    let mut g = game(2, 1);
    let (end, _) = run(&mut g, &[Key::Char('Y'), Key::Enter]);
    assert_eq!((end, g.turns.current, g.calendar.date), (QuitEnd::PlayOn, 2, Date { day_of_month: 1, month: 1, year: 2000 }));
}

/// Rule 19 and intro rule 17: the last player still in confirms; `NextPlayer` changes nothing and shows no box, and the game
/// ends; `normal_end` follows in the main loop (below).
#[test]
fn the_last_player_in_quitting_ends_the_game() {
    let mut g = game(3, 2);
    g.turns.out[0] = true;
    g.turns.out[2] = true;
    let (end, views) = run(&mut g, &[Key::Char('1')]);
    assert_eq!((end, views.len(), g.turns.current), (QuitEnd::GameOver, 1, 2), "only the quit box");
}

/// Each view with the clock's milliseconds when it was shown. R28: the game's end gives no `SoundCue` (its tones go through
/// `Speaker`), so a cue is refused.
struct Stamped {
    clock: ScriptedClock,
    views: Vec<(u32, View)>,
}
impl Presenter for Stamped {
    fn show(&mut self, view: View) {
        self.views.push((self.clock.ms(), view));
    }
    fn cue(&mut self, cue: SoundCue) {
        panic!("Stamped: the game's end cues no sound, got {cue:?}")
    }
}

#[test]
#[should_panic(expected = "cues no sound")]
fn the_stamped_presenter_refuses_a_cue() {
    let clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    Stamped { clock, views: vec![] }.cue(SoundCue::Beep);
}

/// What `normal_end` gave, every time in ms from its start: the views, the tones, the key reads' starts, the flushes.
struct Ended {
    views: Vec<(u32, View)>,
    tones: Vec<(u32, Tone)>,
    read_at: Vec<u32>,
    flushes: usize,
}

/// `normal_end` in the first year (`year_number` 1: table 0 only), with `keys` timed on the clock.
fn end_with(sound_on: bool, keys: Vec<Entry>) -> Ended {
    let clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let start = clock.ms();
    let mut g = game(1, 1);
    g.sound_on = sound_on;
    g.calendar.year_number = 1;
    let scores = FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]);
    let mut input = FakeInput::timed(keys, &clock);
    let mut presenter = Stamped { clock: clock.clone(), views: vec![] };
    let mut speaker = FakeSpeaker::timed(&clock);
    let mut random = ScriptedRandom::new(&[]);
    let mut c = clock.clone();
    {
        let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut c, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        normal_end(&mut p, &mut g, &scores).unwrap();
    }
    input.assert_done();
    scores.assert_done();
    let since = |t: u32| t - start;
    Ended {
        views: presenter.views.into_iter().map(|(t, v)| (since(t), v)).collect(),
        tones: speaker.calls.iter().map(|&(t, tone)| (since(t), tone)).collect(),
        read_at: input.read_at.iter().map(|&t| since(t)).collect(),
        flushes: input.flushes,
    }
}

/// Intro rules 17 and 18 (0000:5CD1-5CDE): the year's table and its key (Esc at 100 ms), the wipe's tone (100 to 103 ms), advert
/// screen 1 and its key (1,000 ms later), screen 2 and its key (2,000 ms later), the second wipe's tone, and nothing after it. The
/// times are each key's scripted delay and the wipe's `Delay(3)`, so the order across the three ports is the order of the times.
#[test]
fn the_normal_end_runs_tables_wipe_advert_and_wipe_in_order() {
    let e = end_with(false, vec![Entry::KeyAfter(100, Key::Esc), Entry::KeyAfter(1000, Key::Enter), Entry::KeyAfter(2000, Key::Char('x'))]);
    let at: Vec<(u32, &str)> = e
        .views
        .iter()
        .map(|(t, v)| {
            let name = match v {
                View::SaveScreen => "save",
                View::HighScores { year: 2000, .. } => "table 2000",
                View::HighScoresClose => "close",
                View::ToolkitAdvert => "advert 1",
                View::ToolkitAdvertMore => "advert 2",
                other => panic!("unexpected view {other:?}"),
            };
            (*t, name)
        })
        .collect();
    assert_eq!(at, [(0, "save"), (0, "table 2000"), (100, "close"), (103, "advert 1"), (1103, "advert 2")]);
    assert_eq!(e.read_at, [0, 103, 1103], "the table's key, then one key per advert screen");
    assert_eq!(e.tones, [(100, Tone::Sound(2000)), (103, Tone::NoSound), (3103, Tone::Sound(2000)), (3106, Tone::NoSound)]);
    assert_eq!(e.flushes, 0, "no read is flushed first (0DB6:631D, 0DB6:63A8)");
}

/// Fault 3 of `intro-credits.md` (R18): `ScreenWipeOut` sounds its tone whatever `sound_on` is (0DB6:4540-4552), so both wipes
/// sound with the sound on as well as off. With the sound on, the table plays its jingle first (rule 19).
#[test]
fn both_wipes_sound_whatever_sound_on_is() {
    for sound_on in [false, true] {
        let e = end_with(sound_on, vec![Entry::KeyAfter(100, Key::Esc), Entry::KeyAfter(1000, Key::Enter), Entry::KeyAfter(2000, Key::Enter)]);
        let wipes = e.tones.iter().filter(|(_, t)| *t == Tone::Sound(2000)).count();
        assert_eq!(wipes, 2, "sound_on {sound_on}");
        assert_eq!(e.tones.last().map(|&(_, t)| t), Some(Tone::NoSound), "sound_on {sound_on}");
    }
}
