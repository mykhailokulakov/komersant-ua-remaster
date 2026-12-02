//! KOM-247 (CR1): the authors' credits on the main screen's `A` with the port fakes (`spec/intro-credits.md` rules 13 to 15,
//! 0000:5BF4-5C16, 0DB6:57AE). Every run uses a `ScriptedRandom` with no draws, so any draw fails, and uses up its `FakeInput`.
//! The expected steps come from the listing: bottom rows 30 down to 16 (0DB6:585C, 0DB6:5A6B), one `Delay(100)` each
//! (0DB6:59E1), the key read only at 16 (0DB6:59E6-59EC).
mod support;
use app::bankruptcy::Ports;
use app::credits::copyright;
use app::main_screen::{handle_key, Action, GameState};
use app::ports::presenter::AUTHOR_BOX_ROWS;
use app::ports::*;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Turns};
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

const START: Timestamp = Timestamp { year: 2000, month: 3, day: 10, hour: 12, minute: 0, second: 0, hundredths: 0 };
/// `MessageBox`'s click after its key (0DB6:0AB2-0AC4).
const CLICK_MS: u32 = 2;

fn game() -> GameState {
    let z = Real48::ZERO;
    let start = StartState {
        player_count: 1,
        players: [Player::default(); MAX_PLAYERS],
        rates: Rates { house_fee: z, land_fee: z, income_tax: z, credit_percent: 9, lent_percent: 7, car_insurance_percent: 50, house_insurance_percent: 50 },
        market: Default::default(),
        history: PriceHistory { land: [z; 12], oil: [z; 12] },
        oil_usage: z,
        game_speed_divisor: 2,
    };
    GameState { start, turns: Turns::at_start(1), calendar: Calendar::at_start(), accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on: false, borrow_count: 0, events: domain::events::EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

/// Each view with the clock's milliseconds since `START` when it was shown. R28: like the terminal adapter, it refuses an
/// `AuthorBox` whose top row would be above row 1 (`bottom` below `AUTHOR_BOX_ROWS`), and a sound cue, which the credits never give.
struct Timed {
    clock: ScriptedClock,
    start: u32,
    views: Vec<(u32, View)>,
}
impl Presenter for Timed {
    fn show(&mut self, view: View) {
        if let View::AuthorBox { bottom } = view {
            assert!(bottom >= AUTHOR_BOX_ROWS, "Timed: AuthorBox at bottom {bottom} puts its top above row 1");
        }
        self.views.push((self.clock.ms() - self.start, view));
    }
    fn cue(&mut self, cue: SoundCue) {
        panic!("Timed: the credits cue no sound, got {cue:?}")
    }
}

/// What a run of `copyright` gave: the timed views, the flushes, the waits, the clock's milliseconds at each key read, and the
/// whole time, all from `START`.
struct Ran {
    views: Vec<(u32, View)>,
    flushes: usize,
    waits: Vec<u32>,
    read_at: Vec<u32>,
    ms: u32,
}

/// Runs `copyright` with `keys`.
fn run(keys: Vec<Entry>) -> Ran {
    let clock = ScriptedClock::new(START);
    let mut input = FakeInput::timed(keys, &clock);
    let mut presenter = Timed { clock: clock.clone(), start: clock.ms(), views: vec![] };
    let mut random = ScriptedRandom::new(&[]);
    let mut c = clock.clone();
    let mut ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut c, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut NoLog };
    copyright(&mut ports);
    input.assert_done();
    let start = presenter.start;
    Ran { views: presenter.views, flushes: input.flushes, waits: input.waits.clone(), read_at: input.read_at.iter().map(|t| t - start).collect(), ms: clock.ms() - start }
}

fn copyright_box() -> View {
    View::MessageBox { title: Line::msg("str_0000_5a14"), text: Line::msg("str_0000_5a28") }
}

/// Rule 13 and R49 item 4 (Q2): only `A` (41h) and `Ф` open the credits; `a` (61h), `ф` and Shift's other letters do nothing.
#[test]
fn only_capital_a_and_ef_open_the_credits() {
    let mut g = game();
    let before = (g.calendar, g.turns, g.start.game_speed_divisor, g.sound_on);
    for key in [Key::Char('A'), Key::Char('Ф')] {
        assert_eq!(handle_key(key, &mut g), Action::Credits, "{key:?}");
    }
    for key in [Key::Char('a'), Key::Char('ф'), Key::Char('Z'), Key::Char('Я'), Key::Char('а'), Key::Char('А')] {
        assert_eq!(handle_key(key, &mut g), Action::Nothing, "{key:?}");
    }
    assert_eq!((g.calendar, g.turns, g.start.game_speed_divisor, g.sound_on), before);
}

/// Rule 13: any key but Enter closes the copyright box, with no author box and no wait but the box's click.
#[test]
fn any_key_but_enter_closes_the_copyright_box() {
    for key in [Key::Esc, Key::Char('x'), Key::Char(' '), Key::Char('A'), Key::Backspace, Key::F(1), Key::Other(0xC8)] {
        let r = run(vec![Entry::Key(key)]);
        let views: Vec<View> = r.views.into_iter().map(|(_, v)| v).collect();
        assert_eq!(views, vec![copyright_box()], "{key:?}");
        assert_eq!((r.flushes, r.waits, r.ms), (1, vec![NO_LIMIT], CLICK_MS), "{key:?}");
    }
}

/// Rule 15 with R59's taller box: on Enter the box is drawn at bottom rows 34 down to 16, each step 100 ms before it is taken off;
/// the only key read is at 16, and a key typed during the rise ends that wait (no flush after the box's).
#[test]
fn enter_raises_the_author_box_and_waits_for_a_key_at_row_16() {
    let r = run(vec![Entry::Key(Key::Enter), Entry::KeyAfter(700, Key::Char('q'))]);
    let mut want = vec![(0, copyright_box())];
    for (step, bottom) in (16..=34u8).rev().enumerate() {
        let at = CLICK_MS + 100 * step as u32;
        let off = if bottom == 16 { at + 100 + 700 } else { at + 100 };
        want.push((at, View::AuthorBox { bottom }));
        want.push((off, View::AuthorBoxOff));
    }
    assert_eq!(r.views, want);
    assert_eq!((r.flushes, r.waits, r.ms), (1, vec![NO_LIMIT, NO_LIMIT], CLICK_MS + 1900 + 700));
}

/// Rule 15 (review r1 SPEC 3): at the stop row the 100 ms delay comes first, then the key wait (0DB6:59E1, then 0DB6:59E6-59F0):
/// the key read starts 100 ms after the box at row 16 is drawn.
#[test]
fn at_row_16_the_delay_comes_before_the_key_wait() {
    let r = run(vec![Entry::Key(Key::Enter), Entry::Key(Key::Char('q'))]);
    let drawn = r.views.iter().find(|(_, v)| *v == View::AuthorBox { bottom: 16 }).map(|(t, _)| *t).unwrap();
    assert_eq!(r.read_at, vec![0, drawn + 100]);
}

/// Rule 14 and R59: the author box shows the four rows of DS:0354, then the remaster credit and its link.
#[test]
fn the_author_box_shows_the_author_rows_then_the_remaster_credit() {
    assert_eq!(
        flat_ids(&[View::AuthorBox { bottom: 16 }]),
        vec!["ds_0354", "ds_0367", "ds_037a", "ds_038d", "rmk_credit_remaster", "rmk_credit_github"]
    );
    assert!(View::AuthorBoxOff.ids().is_empty());
}

/// R28 (review r1 SPEC 2): the recorder refuses an author box the adapter cannot draw, with its top row above row 1.
#[test]
#[should_panic(expected = "Timed: AuthorBox at bottom 8 puts its top above row 1")]
fn the_recorder_refuses_a_box_above_the_screen() {
    let clock = ScriptedClock::new(START);
    let mut t = Timed { clock: clock.clone(), start: clock.ms(), views: vec![] };
    t.show(View::AuthorBox { bottom: 9 });
    t.show(View::AuthorBox { bottom: 8 });
}

/// R28: the recorder refuses a sound cue, which the credits never give.
#[test]
#[should_panic(expected = "the credits cue no sound")]
fn the_recorder_refuses_a_cue() {
    let clock = ScriptedClock::new(START);
    let mut t = Timed { clock: clock.clone(), start: clock.ms(), views: vec![] };
    t.cue(SoundCue::Beep);
}
