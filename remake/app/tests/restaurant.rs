//! KOM-163 (RS1): the restaurant's music. `PlayMusicStep`'s Color Music draws (`spec/comcase-cmr.md` rule 2) and the
//! `PlayJingle` fallback (`spec/restaurant.md` R4). Expected draws are worked out by hand from the listing's formulas.
mod support;
use app::bankruptcy::Ports;
use app::ports::{Timestamp, View};
use app::restaurant::music_block;
use app::sound::{note_hz, play_music_step, Music};
use support::*;

/// What one run of `f` showed, sounded and slept; the scripted draws must all be used (`ScriptedRandom` on drop).
fn run(draws: &[Draw], f: impl FnOnce(&mut Ports)) -> (Vec<View>, Vec<Tone>, Vec<u32>) {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(vec![]);
    let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(draws);
    let mut speaker = FakeSpeaker::default();
    f(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog });
    (presenter.views, speaker.tones(), clock.slept)
}

fn r(n: u16, value: u16) -> Draw {
    Draw::Random { n, value }
}

/// One pass: `Random(8)`, `Random(bound)`, `Random(4)`, `Random(octave)`, each drawing 0.
fn pass(bound: u16, octave: u16) -> [Draw; 4] {
    [r(8, 0), r(bound, 0), r(4, 0), r(octave, 0)]
}

/// Case 1. Record (53, 04h): octave 3, semitone 5, `3CDD` = Round(16 × 0.8) = 13, so 13 div 8 = 1 pass; phase 0 → 1 and
/// `c` = (1 + 5) mod 10 = 6. The spot is (2 + 3 + 1, 1 + 2 + 1) = (6, 4). Record (53, 0Ah): `3CDD` = Round(1024 × 0.8) = 819,
/// 819 div 8 = 102 passes, 408 draws.
#[test]
fn a_note_makes_four_draws_a_pass_in_the_listings_order() {
    let mut m = Music::from_bytes(&[53, 0x04]).unwrap();
    let (views, ..) = run(&[r(8, 2), r(6, 3), r(4, 1), r(3, 2)], |p| play_music_step(p, &mut m, true, true));
    assert_eq!(views, [View::MusicColours { colour: 6, spots: vec![(6, 4)] }]);

    let mut m = Music::from_bytes(&[53, 0x0A]).unwrap();
    let draws: Vec<Draw> = (0..102).flat_map(|_| pass(6, 3)).collect();
    assert_eq!(draws.len(), 408);
    let (views, ..) = run(&draws, |p| play_music_step(p, &mut m, true, true));
    assert_eq!(views, [View::MusicColours { colour: 6, spots: vec![(1, 1); 102] }]);
}

/// Case 2. Phase 0 → 1: b0 = 93 (semitone 9) gives `c` = 10 mod 10 = 0, so `Random(0)`; b0 = 63 (semitone 6) gives `c` = 7,
/// painted as 7 but drawn as `Random(13)` (0DB6:56AA-56B1).
#[test]
fn colour_0_draws_random_0_and_colour_7_draws_random_13() {
    let mut m = Music::from_bytes(&[93, 0x04]).unwrap();
    let (views, ..) = run(&pass(0, 3), |p| play_music_step(p, &mut m, true, true));
    assert_eq!(views, [View::MusicColours { colour: 0, spots: vec![(1, 1)] }]);

    let mut m = Music::from_bytes(&[63, 0x04]).unwrap();
    let (views, ..) = run(&[r(8, 0), r(13, 12), r(4, 0), r(3, 0)], |p| play_music_step(p, &mut m, true, true));
    assert_eq!(views, [View::MusicColours { colour: 7, spots: vec![(13, 1)] }]);
}

/// Case 3. With `DS:469C` = 0 there is no draw, no colour and no phase step (0DB6:5651); the note still plays.
#[test]
fn no_draw_while_the_restaurant_is_not_active() {
    let mut m = Music::from_bytes(&[53, 0x0A]).unwrap();
    let (views, tones, slept) = run(&[], |p| play_music_step(p, &mut m, true, false));
    assert_eq!((views, m.colour_phase), (vec![], 0));
    assert_eq!((tones, slept), (vec![Tone::Sound(165), Tone::NoSound], vec![409, 204, 1]));
}

/// Case 4, and the jingle's sound site. Without the file a block plays `PlayJingle(o)` for each octave (05D0:0426-043E):
/// no draw, no view, and `PlayNote` sounds with `sound_on` off, as the original has no gate there (0DB6:194F, R18).
#[test]
fn the_jingle_makes_no_draw_and_sounds_with_the_sound_off() {
    let (views, tones, slept) = run(&[], |p| music_block(p, None, false, 60, 3..=4));
    assert_eq!(views, []);
    let notes = |o: u8| [(o, 1), (o, 5), (o, 8), (o + 1, 1), (o + 1, 8), (o + 1, 5), (o + 1, 1), (o + 1, 1)];
    let want: Vec<Tone> = [3, 4].into_iter().flat_map(notes).flat_map(|(o, s)| [Tone::Sound(note_hz(o, s)), Tone::NoSound]).collect();
    assert_eq!(tones, want);
    assert_eq!(&tones[..2], [Tone::Sound(131), Tone::NoSound], "C3 first");
    let one = [200, 200, 400, 800, 100, 200, 200, 400, 100, 800];
    assert_eq!(slept, [one, one].concat());
}

/// Case 5. Two records, three notes: the position wraps to the first record and the phase goes on 1, 2, 3, so the colours
/// are (1 + 5), (2 + 9) mod 10 and (3 + 5): 6, 1 and 8. From phase 15 the next note, the second record again, uses phase 0:
/// (0 + 9) = 9.
#[test]
fn the_position_and_the_phase_carry_from_note_to_note() {
    let mut m = Music::from_bytes(&[53, 0x04, 93, 0x04]).unwrap();
    let draws = [pass(6, 3), pass(1, 3), pass(8, 3)].concat();
    let (views, ..) = run(&draws, |p| (0..3).for_each(|_| play_music_step(p, &mut m, true, true)));
    let colours: Vec<u8> = views.iter().map(|v| if let View::MusicColours { colour, .. } = v { *colour } else { 99 }).collect();
    assert_eq!((colours, m.colour_phase), (vec![6, 1, 8], 3));

    m.colour_phase = 15;
    let (views, ..) = run(&pass(9, 3), |p| play_music_step(p, &mut m, true, true));
    assert_eq!((views, m.colour_phase), (vec![View::MusicColours { colour: 9, spots: vec![(1, 1)] }], 0));
}

/// A block with the file open plays `notes` steps with their colours (05D0:03FA-0422); the tone only with `sound_on`
/// (0DB6:55FE), the colours either way. The second note's colour is (2 + 5) = 7, drawn as `Random(13)`.
#[test]
fn a_block_with_the_file_plays_its_notes_with_colours_and_gates_only_the_tone() {
    for sound_on in [true, false] {
        let mut m = Music::from_bytes(&[53, 0x04]).unwrap();
        let (views, tones, _) = run(&[pass(6, 3), pass(13, 3)].concat(), |p| music_block(p, Some(&mut m), sound_on, 2, 3..=6));
        assert_eq!(views.len(), 2);
        let tone = if sound_on { vec![Tone::Sound(165)] } else { vec![] };
        assert_eq!(tones, [tone.clone(), vec![Tone::NoSound], tone, vec![Tone::NoSound]].concat());
    }
}

/// The ids the new views show (catalogue `str_05d0_01f4`, «Color Music»).
#[test]
fn the_window_shows_its_title_and_the_colours_show_no_text() {
    assert_eq!(View::ColorMusic.ids(), [app::ports::presenter::COLOR_MUSIC_TITLE]);
    assert_eq!(View::ColorMusic.ids()[0].0, "str_05d0_01f4");
    assert_eq!(View::MusicColours { colour: 1, spots: vec![] }.ids(), []);
}

/// One port call, in the order the step made it: the shared log of the three test-local ports below.
#[derive(Debug, PartialEq)]
enum Event {
    Sound(u16),
    NoSound,
    Colours(u8),
    Sleep(u32),
}
type Log = std::rc::Rc<std::cell::RefCell<Vec<Event>>>;

/// R28: `Presenter`, `Speaker` and `Clock` take any value, so there is nothing for these to refuse; only `MusicColours` is
/// expected here, and any other view fails the test.
struct LogPorts(Log);
impl app::ports::Presenter for LogPorts {
    fn show(&mut self, view: View) {
        match view {
            View::MusicColours { colour, .. } => self.0.borrow_mut().push(Event::Colours(colour)),
            other => panic!("LogPorts: unexpected view {other:?}"),
        }
    }
    fn cue(&mut self, cue: app::ports::SoundCue) {
        panic!("LogPorts: unexpected cue {cue:?}");
    }
}
impl app::ports::Speaker for LogPorts {
    fn sound(&mut self, hz: u16) {
        self.0.borrow_mut().push(Event::Sound(hz));
    }
    fn no_sound(&mut self) {
        self.0.borrow_mut().push(Event::NoSound);
    }
}
impl app::ports::Clock for LogPorts {
    fn now(&self) -> Timestamp {
        Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 }
    }
    fn sleep(&mut self, ms: u32) {
        self.0.borrow_mut().push(Event::Sleep(ms));
    }
}

/// QUAL 1: `Sound` (0DB6:564C), then the colours (0DB6:5651-5751), then `Delay(51)`, `NoSound`, `Delay(25)`, `Delay(6)`
/// (0DB6:575C-578D), for record (53, 37h): `3CDD` = 102, 12 passes.
#[test]
fn a_note_sounds_then_draws_its_colours_then_waits() {
    let log = Log::default();
    let (mut presenter, mut speaker, mut clock) = (LogPorts(log.clone()), LogPorts(log.clone()), LogPorts(log.clone()));
    let mut input = FakeInput::new(vec![]);
    let mut random = ScriptedRandom::new(&(0..12).flat_map(|_| pass(6, 3)).collect::<Vec<_>>());
    let mut m = Music::from_bytes(&[53, 0x37]).unwrap();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    play_music_step(&mut p, &mut m, true, true);
    let want = [Event::Sound(165), Event::Colours(6), Event::Sleep(51), Event::NoSound, Event::Sleep(25), Event::Sleep(6)];
    assert_eq!(*log.borrow(), want);
}

/// QUAL 4: the pass count is the low byte of `3CDD idiv 8` (0DB6:56FC-5705). Nibble 12: `3CDD` = Round(4096 × 0.8) = 3277,
/// 409 passes, kept as 409 - 256 = 153, so 612 draws. Nibble 15: `3CDD` = -26214, `idiv 8` = -3276 = F334h, low byte 34h =
/// 52 passes, 208 draws.
#[test]
fn the_pass_count_is_the_low_byte_of_3cdd_div_8() {
    for (b1, passes) in [(0x0C, 153), (0x0F, 52)] {
        let mut m = Music::from_bytes(&[53, b1]).unwrap();
        let draws: Vec<Draw> = (0..passes).flat_map(|_| pass(6, 3)).collect();
        let (views, ..) = run(&draws, |p| play_music_step(p, &mut m, false, true));
        assert_eq!(views, [View::MusicColours { colour: 6, spots: vec![(1, 1); passes] }], "b1 = {b1:#x}");
    }
}

// ---- KOM-171 (RS2): the visit, `spec/restaurant.md` R2 to R7, through `restaurant_visit` and the chain ----

use app::daily_events::{daily_events, Stop};
use app::main_screen::GameState;
use app::ports::{Key, Line};
use app::restaurant::restaurant_visit;
use core::ops::ControlFlow;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::events::EventState;
use domain::market::Market;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}
/// `Roll(3)` = `v + 1`.
fn r3(v: u16) -> Draw {
    r(3, v)
}
/// Above every chance (seed FFFFFFFFh).
fn never() -> Draw {
    Draw::Real(random_real_of(0xFFFF_FFFF))
}
/// Below every chance (seed 1).
fn tiny() -> Draw {
    Draw::Real(random_real_of(1))
}

/// Player 1 of `count`, on 10 March 2000, BC 20 and 1000000 in money; oil at 16; no music file.
fn game(count: u8) -> GameState {
    let zero = Real48::ZERO;
    let mut players = [Player::default(); MAX_PLAYERS];
    for pl in players.iter_mut() {
        *pl = Player { money: int(1_000_000), rating: int(20), ..Player::default() };
    }
    let start = StartState {
        player_count: count,
        players,
        rates: Rates { house_fee: zero, land_fee: zero, income_tax: zero, credit_percent: 9, lent_percent: 7, car_insurance_percent: 60, house_insurance_percent: 70 },
        market: Market { oil_price: int(16), land_price: int(230), ..Market::default() },
        history: PriceHistory { land: [zero; 12], oil: [zero; 12] },
        oil_usage: zero,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 10, month: 3, year: 2000 };
    let names = vec!["a".into(), "b".into()];
    let turns = Turns { current: 1, round_wrapped: false, ..Turns::at_start(count) };
    GameState { start, turns, calendar, accounts: [Accounts::default(); MAX_PLAYERS], names, score: 0, sound_on: false, borrow_count: 0, events: EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

struct Visit {
    views: Vec<View>,
    tones: Vec<Tone>,
    slept: Vec<u32>,
}

/// Runs `f` with `draws` (all to be drawn) and `keys` (all to be read).
fn visit<T>(g: &mut GameState, draws: &[Draw], keys: &[Key], f: impl FnOnce(&mut GameState, &mut Ports) -> T) -> (T, Visit) {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys.iter().map(|k| Entry::Key(*k)).collect());
    let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(draws);
    let mut speaker = FakeSpeaker::default();
    let out = f(g, &mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog });
    input.assert_done();
    random.finish();
    (out, Visit { views: presenter.views, tones: speaker.tones(), slept: clock.slept })
}

fn go(g: &mut GameState, p: &mut Ports) -> ControlFlow<Stop> {
    restaurant_visit(g, p).unwrap()
}

/// `MessageBox`'s click.
const CLICK: [Tone; 2] = [Tone::Sound(1000), Tone::NoSound];

/// The jingle's tones for `octaves` (`PlayJingle`, 05D0:0100).
fn jingles(octaves: &[u8]) -> Vec<Tone> {
    let notes = |o: u8| [(o, 1), (o, 5), (o, 8), (o + 1, 1), (o + 1, 8), (o + 1, 5), (o + 1, 1), (o + 1, 1)];
    octaves.iter().flat_map(|&o| notes(o)).flat_map(|(o, s)| [Tone::Sound(note_hz(o, s)), Tone::NoSound]).collect()
}

/// RS2 case 1 (R3): without a party there is no gift draw, no gift and no greeting. A quiet visit is block 1's roll, the
/// stranger's `U` and the bill's `U`, and one box, the bill. R2: the visit is counted.
#[test]
fn no_gift_and_no_greeting_without_a_party() {
    let mut g = game(1);
    let (flow, v) = visit(&mut g, &[r3(0), never(), never()], &[Key::Enter], go);
    assert_eq!(flow, ControlFlow::Continue(()));
    assert_eq!(flat_ids(&v.views), ["str_05d0_0200", "str_05d0_02ab"]);
    assert_eq!(g.events.restaurant_visits[0], 1);
    assert_eq!(v.tones, [jingles(&[3, 4, 5, 6]), CLICK.to_vec()].concat(), "the ungated jingle, then the click");
}

/// R3: at a party the gift's `U` comes first: «Друзья» / «Прими скромную сумму в » + `FormatMoney(gift, 1)`, a one-second wait
/// that moves the play-time origin, then «Метрдотель» / «Добро пожаловать в наш ресторан!». The festive bill draws twice (R6),
/// and the visit clears `party_pending` (R7).
#[test]
fn a_party_brings_the_gift_and_the_greeting_first() {
    let mut g = game(1);
    g.calendar.party_pending = true;
    g.calendar.year_number = 1;
    let (_, v) = visit(&mut g, &[never(), r3(0), never(), never(), never()], &[Key::Enter; 3], go);
    assert_eq!(flat_ids(&v.views), ["str_05d0_01a9", "str_05d0_01b0", "str_05d0_01c8", "str_05d0_01d3", "str_05d0_0200", "str_05d0_02ab"]);
    assert_eq!(v.slept.iter().filter(|&&ms| ms == 1000).count(), 1);
    assert_eq!((g.calendar.play_time_origin, g.calendar.party_pending), (1, false));
}

/// RS2 case 2 (R5): the stranger's `U` is drawn even when the player already holds stolen oil; the flag then keeps him away, so
/// no block 2, no box and no timer change follow.
#[test]
fn the_strangers_draw_is_always_made() {
    let mut g = game(1);
    g.events.stolen_oil_flag[0] = true;
    g.events.stolen_oil_timer[0] = 5;
    let (_, v) = visit(&mut g, &[r3(0), tiny(), never()], &[Key::Enter], go);
    assert_eq!(flat_ids(&v.views), ["str_05d0_0200", "str_05d0_02ab"]);
    assert_eq!(g.events.stolen_oil_timer[0], 5);
}

/// R5 whole, in the draw order of the spec's table: the stranger clears both timers; the offer (stolen, divisor 3, the barrels'
/// `U`, no cut: 60000 barrels at 16 / 3 cost less than the cash); the title `Roll(4)` = 4 is «Чувак!» (`ds_1c42`); block 3;
/// `1` buys, so the stolen timer is `Roll(10) + 6` = 7; block 4; then RS2 case 5: four rolls of 3 shift the origin by
/// (12 div 4) * 34 = 102 seconds. Without the file each block plays its jingles: octaves 3-6, 2-4, 1-2, 3.
#[test]
fn the_stranger_sells_stolen_oil_in_the_listings_order() {
    let mut g = game(1);
    g.events.court_timer[0] = 3;
    let draws = [r3(2), tiny(), r3(2), tiny(), r(3, 1), never(), r(4, 3), r3(2), r(10, 0), r3(2), never()];
    let (_, v) = visit(&mut g, &draws, &[Key::Enter, Key::Enter, Key::Char('1'), Key::Enter], go);
    assert_eq!(
        flat_ids(&v.views),
        ["str_05d0_0200", "str_05d0_0209", "ds_1c42", "str_05d0_0241", "str_05d0_0255", "str_05d0_0267", "str_05d0_0274", "str_05d0_0200", "str_05d0_02ab"]
    );
    let e = g.events;
    assert!(e.stolen_oil_flag[0]);
    assert_eq!((e.stolen_oil_timer[0], e.court_timer[0], g.calendar.play_time_origin), (7, 0, 102));
    assert_eq!(e.oil_offer_price, int(16).div(int(3)).unwrap());
    assert_eq!(g.start.players[0].oil, e.oil_offer_barrels[0]);
    assert_eq!(e.oil_deal_cost, e.oil_offer_barrels[0].mul(e.oil_offer_price).unwrap());
    assert_eq!(g.start.players[0].money, int(1_000_000).sub(e.oil_deal_cost).unwrap().sub(params_bill(&v.views)).unwrap());
    let c = CLICK.to_vec();
    let want = [jingles(&[3, 4, 5, 6]), c.clone(), jingles(&[2, 3, 4]), c.clone(), jingles(&[1, 2]), c.clone(), jingles(&[3]), c.clone()].concat();
    assert_eq!(v.tones, want);
}

/// The plain bill of R6 for BC 20 and `U` of seed FFFFFFFFh: half² = 100, so `100 * 10.0 * U + 100`; its box shows once.
fn params_bill(views: &[View]) -> Real48 {
    assert_eq!(params_of(views, "str_05d0_02ab").len(), 1);
    int(100).mul(Real48::from_regs(0x84, 0, 0x2000)).unwrap().mul(random_real_of(0xFFFF_FFFF)).unwrap().add(int(100)).unwrap()
}

/// R5.6: any key outside the yes set declines: no timer draw, no oil, no cost; the stolen flag drawn for the offer stays.
#[test]
fn any_other_key_declines_the_offer() {
    let mut g = game(1);
    let draws = [r3(0), tiny(), r3(0), tiny(), r(3, 1), never(), r(4, 0), r3(0), r3(0), never()];
    let (_, v) = visit(&mut g, &draws, &[Key::Enter, Key::Enter, Key::Char('Д'), Key::Enter], go);
    assert_eq!(flat_ids(&v.views)[2], "ds_1c0c");
    assert_eq!((g.start.players[0].oil, g.events.oil_deal_cost, g.events.stolen_oil_timer[0]), (Real48::ZERO, Real48::ZERO, 0));
    assert!(g.events.stolen_oil_flag[0]);
    assert_eq!(g.calendar.play_time_origin, 34, "rolls 1 + 1 + 1 + 1 = 4");
}

/// R2 and R4 with the file open: the visit clears `colour_phase` (05D0:0305), opens «Color Music», plays `Roll(3) * 60` notes
/// with their colours (a record of length 1 makes no colour pass, so no draw), and after the bill sets `TextBackground(1)`.
/// 60 notes from phase 0 end at phase 12; from the old phase 9 they would end at 5.
#[test]
fn with_the_file_the_window_opens_and_the_bill_restores_the_background() {
    let mut g = game(1);
    let mut m = Music::from_bytes(&[53, 0x00]).unwrap();
    m.colour_phase = 9;
    g.music = Some(m);
    let (_, v) = visit(&mut g, &[r3(0), never(), never()], &[Key::Enter], go);
    assert_eq!(v.views.first(), Some(&View::ColorMusic));
    assert_eq!(v.views.iter().filter(|w| matches!(w, View::MusicColours { .. })).count(), 60);
    assert_eq!(v.views.last(), Some(&View::TextBackground(1)));
    assert_eq!(g.music.unwrap().colour_phase, 12);
    assert_eq!(View::TextBackground(1).ids(), []);
}

/// RS2 case 7 (R7, N9), one player: a bill that leaves the cash below 0 shows «Официант» / «Нечего ходить по кабакам если денег
/// нет!», then `Bankruptcy` runs inside the visit (its first box `str_0db6_45d2`; the sale draws `Random(2)` and `Random(30)`),
/// and with one player the game ends after the score table (KOM-175): the visit breaks with `Stop::Game`, no key is read after
/// the table's.
#[test]
fn a_bill_below_the_cash_runs_bankruptcy_and_ends_a_one_player_game() {
    let mut g = game(1);
    g.start.players[0].money = int(10);
    g.start.players[0].land = int(1);
    let draws = [r3(0), never(), never(), r(2, 0), r(30, 0)];
    let (flow, v) = visit(&mut g, &draws, &[Key::Enter; 6], go);
    assert_eq!(flow, ControlFlow::Break(Stop::Game));
    let ids = flat_ids(&v.views);
    assert_eq!(&ids[..5], ["str_05d0_0200", "str_05d0_02ab", "str_05d0_0200", "str_05d0_02bd", "str_0db6_45d2"]);
    assert_eq!(boxes(&v.views).last().unwrap().0, Line::msg("str_0db6_4757").then(Line::name("a")));
}

/// RS2 case 7 with two players, through the chain: the birthday visit (E4) bankrupts player 1, who leaves; the chain goes on
/// with the next check for player 2, as the original reads `DS:4695` again: E6's roll fires for player 2's 3-room house and E9
/// burns it, ending the chain for the day, not the game.
#[test]
fn a_player_who_leaves_in_the_visit_leaves_the_rest_of_the_chain_to_the_next() {
    let mut g = game(2);
    g.start.players[0].money = int(-1_000_000);
    g.start.players[0].land = int(1);
    g.start.players[0].birthday = domain::start::Birthday { month: 3, day: 10 };
    g.start.players[1].house_rooms = 3;
    let draws = [never(), r3(0), never(), never(), never(), r(2, 0), r(30, 0), tiny()];
    let keys = [Key::Enter; 10]; // E4, gift, greeting, bill, debt, two bankruptcy boxes, farewell, next player, E9
    let (end, _) = visit(&mut g, &draws, &keys, |g, p| daily_events(g, p).unwrap());
    assert_eq!(end, ControlFlow::Break(Stop::Day), "E9 ended the chain; the game goes on");
    assert_eq!((g.turns.current, g.turns.out[0]), (2, true));
    assert_eq!(g.start.players[1].house_rooms, 0, "E9 burnt player 2's house");
}

/// KOM-171 QUAL 2 (R7 from E4 and E5): a one-player bankruptcy in a visit called by the birthday or the jubilee ends the game
/// inside the chain: `daily_events` returns `Stop::Game`, and no later check draws. Money 10 and BC 20: the festive bill is above
/// the cash; there is nothing to sell.
#[test]
fn a_bankruptcy_in_a_birthday_or_jubilee_visit_ends_a_one_player_game() {
    let sale = [r(2, 0), r(30, 0)];
    // E4: E4's box, the gift (year 0 makes it 1.0), the greeting, the bill, the waiter, then Bankruptcy's three boxes and the
    // one-player score table (KOM-175)
    let mut g = game(1);
    g.start.players[0].money = int(10);
    g.start.players[0].birthday = domain::start::Birthday { month: 3, day: 10 };
    let draws = [&[never(), r3(0), never(), never(), never()][..], &sale].concat();
    let (end, _) = visit(&mut g, &draws, &[Key::Enter; 9], |g, p| daily_events(g, p).unwrap());
    assert_eq!(end, ControlFlow::Break(Stop::Game), "from E4");
    // E5: its roll and box, no gift, the bill, the waiter, then Bankruptcy's three boxes and the score table
    let mut g = game(1);
    g.start.players[0].money = int(10);
    g.calendar.anniversary_on = true;
    let draws = [&[tiny(), r3(0), never(), never(), never()][..], &sale].concat();
    let (end, _) = visit(&mut g, &draws, &[Key::Enter; 7], |g, p| daily_events(g, p).unwrap());
    assert_eq!(end, ControlFlow::Break(Stop::Game), "from E5");
}
