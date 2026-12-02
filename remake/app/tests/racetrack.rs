//! KOM-177 (RC2): the racetrack's bet, race and result (`spec/races.md` RC3 to RC8) through `racetrack` with the port fakes, test
//! cases 1, 5 and 6 at the use case's level. The expected views, tones and times are built here from the listing's sequence,
//! not from the code: every race below is the same one, in which lanes 2 to 4 stop on their first tick and lane 1 moves by
//! exactly 1 a tick (U = 0, `Random(2)` = 1), so it laps on every 67th sweep (Round(3 + 67) = 70) and wins at sweep 268.
#[allow(dead_code)] // the shared fakes
mod support;
use app::bankruptcy::Ports;
use app::casino::Gambler;
use app::ports::*;
use app::racetrack::racetrack;
use domain::money::format_money;
use domain::real48::Real48;
use support::*;

const SWEEPS: u8 = 67;
const LAPS: u32 = 4;
/// 12:00:00 in milliseconds since midnight, where every run starts.
const NOON_MS: u32 = 43_200_000;

fn bytes(hex: &str) -> Real48 {
    let b: Vec<u8> = (0..6).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    Real48::from_bytes(b.try_into().unwrap())
}

/// The field at U = DEADBEEFh / 2^32 for every lane: horses 3, 7, 1 and 12 (as in `daily_events.rs`).
fn field_draws() -> Vec<Draw> {
    let u = Draw::Real(random_real_of(0xDEAD_BEEF));
    let r = |value| Draw::Random { n: 12, value };
    vec![u, r(2), u, r(2), r(6), u, r(0), u, r(11)]
}
const HORSES: [&str; 4] = ["ds_0296", "ds_02c6", "ds_027e", "ds_0302"];
/// Lane 1's odds `3 * U + 1` (`races.rs` domain test) and, from rtl_emu.py (1462:09A4 mul, 0992 add, 0998 sub), its win on a bet
/// of 100 (`odds * 100`) and the cash after it, `(1000 - 100) + win`.
const WIN: &str = "890ae0cd7934";
const CASH_AFTER_WIN: &str = "8b0378739e1d";

struct Race {
    money: Real48,
    play_time_origin: i32,
    views: Vec<View>,
    cues: Vec<SoundCue>,
    calls: Vec<(u32, Tone)>,
    flushes: usize,
}

/// Runs the racetrack from 12:00:00 with cash 1000, `play_time_origin` 100, the lane key `lane`, the bet lines, then the
/// result box's key; every key and draw is used.
fn run(sound_on: bool, lane: char, lines: &[&str]) -> Race {
    let clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut script = vec![Entry::Key(Key::Char(lane))];
    for line in lines {
        script.push(Entry::Line(line.to_string()));
        if *line == "2000" {
            script.push(Entry::Key(Key::Enter)); // the «Секретарь» box
        }
    }
    script.push(Entry::Key(Key::Enter)); // the result box
    let mut input = FakeInput::timed(script, &clock);
    let mut presenter = FakePresenter::default();
    let mut random = ScriptedRandom::new(&[field_draws(), one_horse_race()].concat());
    let mut speaker = FakeSpeaker::timed(&clock);
    let mut c = clock.clone();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut c, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    let (mut money, mut play_time_origin) = (Real48::from_i32(1000), 100);
    racetrack(&mut Gambler { money: &mut money, play_time_origin: &mut play_time_origin, sound_on }, &mut p).unwrap();
    input.assert_done();
    random.finish();
    Race { money, play_time_origin, views: presenter.views, cues: presenter.cues, calls: speaker.calls, flushes: input.flushes }
}

/// The views of the race itself: each sweep's markers, the laps' texts and the mishaps, then the winner's line.
fn race_views() -> Vec<View> {
    let horse = |lane: usize| MessageId(HORSES[lane - 1]);
    let mut v: Vec<View> = (1..=4).map(|lane| View::RaceMarker { lane, col: 1 }).collect();
    v.push(View::RaceMarker { lane: 1, col: 2 });
    for (lane, mishap) in [(2, "ds_030e"), (3, "ds_0322"), (4, "ds_0336")] {
        v.push(View::RaceMishap { horse: horse(lane), mishap: MessageId(mishap) });
    }
    for sweep in 3..=u32::from(SWEEPS) * LAPS {
        v.push(View::RaceMarker { lane: 1, col: ((sweep - 1) % u32::from(SWEEPS) + 1) as u8 });
        if sweep % u32::from(SWEEPS) == 0 {
            v.push(View::RaceLap { lane: 1, lap: (sweep / u32::from(SWEEPS)) as u8 });
            v.push(View::RaceNextLap { horse: horse(1) });
        }
    }
    v.push(View::RaceWinner { horse: horse(1) });
    v
}

/// The `Speaker` calls with their virtual milliseconds: the start tone 400 Hz, off after `WaitSeconds(2)`; per sweep and lane a
/// tone of `lane * 20` Hz, off after `lane` ms, then `lane * 10` ms; on a lap, before lane 1's tone, `lap * 1000` Hz for 400 ms;
/// then the result box's click. With the sound off only the gated `Sound` calls go; every `NoSound` and delay stays.
fn race_calls(sound_on: bool) -> Vec<(u32, Tone)> {
    let mut v = vec![];
    let mut ms = NOON_MS;
    let tone = |v: &mut Vec<_>, ms: u32, hz: u16, gap: u32| {
        if sound_on {
            v.push((ms, Tone::Sound(hz)));
        }
        v.push((ms + gap, Tone::NoSound));
    };
    tone(&mut v, ms, 400, 2000);
    ms += 2000;
    for sweep in 1..=u32::from(SWEEPS) * LAPS {
        for lane in 1..=4u32 {
            if lane == 1 && sweep % u32::from(SWEEPS) == 0 {
                tone(&mut v, ms, (sweep / u32::from(SWEEPS) * 1000) as u16, 400);
                ms += 400;
            }
            tone(&mut v, ms, (lane * 20) as u16, lane);
            ms += lane * 11;
        }
    }
    v.extend([(ms, Tone::Sound(1000)), (ms + 2, Tone::NoSound)]);
    v
}

fn win_box() -> View {
    let text = Line::with("str_0db6_223b", vec![Param::Money(format_money(bytes(WIN), true).unwrap())]);
    View::MessageBox { title: Line::msg("str_0db6_222f"), text }
}

/// KOM-177 cases 5 and 6, and RC8's win: lane 1 bet 100 wins. `play_time_origin` gains 2 for `WaitSeconds(2)` and the race's
/// seconds: t0 at 12:00:02, the end 31 080 ms later at 12:00:33.08, so 31. The tones and the delays run as `race_calls` says,
/// with the sound on and off. The cash is (1000 - 100) + odds * 100.
#[test]
fn a_won_race_pays_the_odds_and_does_not_count_as_play_time() {
    for sound_on in [true, false] {
        let r = run(sound_on, '1', &["100"]);
        let mut want = vec![View::RaceChoice { horse: MessageId(HORSES[0]) }, View::RaceBetPrompt, View::RaceTrack];
        want.extend(race_views());
        want.push(win_box());
        assert_eq!(r.views[1..], want);
        assert_eq!(r.play_time_origin, 100 + 2 + 31);
        assert_eq!(r.money.to_bytes(), bytes(CASH_AFTER_WIN).to_bytes());
        assert_eq!(r.calls, race_calls(sound_on), "sound_on {sound_on}");
        assert!(r.cues.is_empty());
        // KOM-230: one flush after each of the 267 sweeps that do not end the race, then the result box's (268 in all)
        assert_eq!(r.flushes, 268);
    }
}

/// RC8's loss: lane 2 stopped, lane 1 won; «Увы!» / «Вы проиграли!», and the stake stays taken.
#[test]
fn a_lost_race_keeps_the_stake() {
    let r = run(true, '2', &["100"]);
    assert_eq!(r.views[1], View::RaceChoice { horse: MessageId(HORSES[1]) });
    assert_eq!(r.views.last(), Some(&View::MessageBox { title: Line::msg("str_0db6_2248"), text: Line::msg("str_0db6_224d") }));
    assert_eq!(r.money, Real48::from_i32(900));
}

/// KOM-177 case 1 (RC3, F2) at the use case: with cash 1000, «1000» is asked again with no box, «2000» gets «Секретарь» /
/// «У Вас нет столько денег!» (without the original's 12 blanks, coordinator Q2), a line `Val` refuses beeps and is read again
/// from its entry point (`ReadRealInRange`, KOM-158), and «100» is taken.
#[test]
fn the_bet_is_read_again_until_it_is_below_the_cash() {
    let r = run(true, '1', &["1000", "2000", "x", "100"]);
    let short = View::MessageBox { title: Line::msg("str_0db6_2180"), text: Line::msg("str_0db6_218a") };
    let want = [View::RaceBetPrompt, View::RaceBetPrompt, short, View::RaceBetPrompt, View::LineAgain, View::RaceTrack];
    assert_eq!(r.views[2..8], want);
    assert_eq!(r.cues, vec![SoundCue::Beep]);
    assert_eq!(r.money.to_bytes(), bytes(CASH_AFTER_WIN).to_bytes());
}

/// RC2: Esc and `0` still leave before any bet, with nothing drawn but the field.
#[test]
fn leaving_before_the_bet_costs_nothing() {
    for key in [Key::Esc, Key::Char('0')] {
        let clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
        let mut input = FakeInput::new(vec![Entry::Key(key)]);
        let mut presenter = FakePresenter::default();
        let mut random = ScriptedRandom::new(&field_draws());
        let mut speaker = FakeSpeaker::default();
        let mut c = clock.clone();
        let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut c, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        let (mut money, mut origin) = (Real48::from_i32(1000), 100);
        racetrack(&mut Gambler { money: &mut money, play_time_origin: &mut origin, sound_on: true }, &mut p).unwrap();
        random.finish();
        assert_eq!((money, origin, presenter.views.len(), speaker.calls.len()), (Real48::from_i32(1000), 100, 1, 0));
    }
}

/// KOM-230 (races.md F1): the four horses all stop on the first sweep, so after the mishaps no lap is ever run and the race never
/// ends: lanes 1 to 4 draw U = 0, `Random(2)` = 0 and a drop-out U = 0, then `Roll(3)` once each.
fn all_out_draws() -> Vec<Draw> {
    let zero = Draw::Real(random_real_of(0));
    let stop = [zero, Draw::Random { n: 2, value: 0 }, zero];
    let mut d = [stop, stop, stop, stop].concat();
    d.extend([0, 1, 2, 0].map(|value| Draw::Random { n: 3, value }));
    d
}

/// What a player types during the race, as `TerminalInput::flush` sees it: the events typed since the last flush.
#[derive(Clone, Copy, Debug)]
enum Typed {
    /// A key the game reads (`Press::Key`); the flush drops it.
    Key(Key),
    /// Ctrl-C (`Press::Interrupt`).
    CtrlC,
}
const CTRL_C: &str = "Ctrl-C: the terminal is restored and the game ends with 130";

/// The input of the race: `keys` answers the reads before it, and each `flush` takes the next batch of `typed`. Like
/// `TerminalInput::flush`, which drains every typed event and calls `interrupt()` (restore, exit 130, never returns) on a Ctrl-C
/// among them, a batch with `CtrlC` panics with `CTRL_C` whatever comes before it; other keys are dropped. R28: a batch key must
/// be one the port returns (no control code in a `Char`, F1 to F10 only); the race never polls, so `key_pressed` fails; when
/// `typed` runs out, the flush fails with "flushes ran out", which is where a test of a race that never ends stops it.
struct RaceKeys {
    keys: FakeInput,
    typed: std::collections::VecDeque<Vec<Typed>>,
}
impl RaceKeys {
    fn new(keys: FakeInput, typed: Vec<Vec<Typed>>) -> Self {
        for k in typed.iter().flatten() {
            match k {
                Typed::Key(Key::Char(c)) => assert!(!c.is_control(), "RaceKeys: Char({c:?}) is a control code, which the port never returns"),
                Typed::Key(Key::F(n)) => assert!((1..=10).contains(n), "RaceKeys: F{n} is not a key the original reads"),
                _ => {}
            }
        }
        Self { keys, typed: typed.into() }
    }
    /// R28: fails on a batch never flushed or a key or line never read.
    fn assert_done(&self) {
        assert!(self.typed.is_empty(), "RaceKeys: {} batch unused: {:?}", self.typed.len(), self.typed);
        self.keys.assert_done();
    }
}
impl PlayerInput for RaceKeys {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        self.keys.next_key(wait_ms)
    }
    fn read_line(&mut self, max: usize) -> String {
        self.keys.read_line(max)
    }
    fn flush(&mut self) {
        let batch = self.typed.pop_front().expect("RaceKeys: flushes ran out");
        assert!(!batch.iter().any(|t| matches!(t, Typed::CtrlC)), "{CTRL_C}");
    }
    fn key_pressed(&mut self) -> bool {
        panic!("RaceKeys: the race does not poll, key_pressed was called")
    }
    fn input_line(&mut self) -> &mut CrtLine {
        self.keys.input_line()
    }
}

/// The keys before the race (lane 1, a bet of 100) and the batches typed after each sweep.
fn race_keys(clock: &ScriptedClock, typed: Vec<Vec<Typed>>) -> RaceKeys {
    RaceKeys::new(FakeInput::timed(vec![Entry::Key(Key::Char('1')), Entry::Line("100".into())], clock), typed)
}

/// Runs a bet of 100 on lane 1 in the race of `all_out_draws` until `input` ends it; returns the end's message, the views from
/// the track line on and the `Speaker` calls, after checking that every draw was used and no other.
fn all_out_race(input: &mut dyn PlayerInput, clock: &ScriptedClock) -> (String, Vec<View>, Vec<(u32, Tone)>) {
    let mut presenter = FakePresenter::default();
    let mut random = ScriptedRandom::new(&[field_draws(), all_out_draws()].concat());
    let mut speaker = FakeSpeaker::timed(clock);
    let mut c = clock.clone();
    let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut p = Ports { presenter: &mut presenter, input, clock: &mut c, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        let (mut money, mut origin) = (Real48::from_i32(1000), 100);
        let _ = racetrack(&mut Gambler { money: &mut money, play_time_origin: &mut origin, sound_on: true }, &mut p);
    }))
    .expect_err("a race with every horse out never ends");
    random.finish();
    let end = end.downcast_ref::<String>().cloned().unwrap_or_default();
    let track = presenter.views.iter().position(|v| *v == View::RaceTrack).expect("the track line is drawn");
    (end, presenter.views.split_off(track + 1), speaker.calls)
}

/// The race's views and `Speaker` calls over `sweeps` sweeps of `all_out_draws`, from the listing's sequence (RC4, RC5): the
/// four markers at column 1, the four mishaps, then nothing drawn; the start tone, then every sweep every lane's tone and delays.
fn all_out_expected(sweeps: u32) -> (Vec<View>, Vec<(u32, Tone)>) {
    let horse = |lane: usize| MessageId(HORSES[lane - 1]);
    let mut views: Vec<View> = (1..=4).map(|lane| View::RaceMarker { lane, col: 1 }).collect();
    for (lane, mishap) in [(1, "ds_030e"), (2, "ds_0322"), (3, "ds_0336"), (4, "ds_030e")] {
        views.push(View::RaceMishap { horse: horse(lane), mishap: MessageId(mishap) });
    }
    let mut calls = vec![(NOON_MS, Tone::Sound(400)), (NOON_MS + 2000, Tone::NoSound)];
    let mut ms = NOON_MS + 2000;
    for _ in 0..sweeps {
        for lane in 1..=4u32 {
            calls.extend([(ms, Tone::Sound((lane * 20) as u16)), (ms + lane, Tone::NoSound)]);
            ms += lane * 11;
        }
    }
    (views, calls)
}

fn noon() -> ScriptedClock {
    ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 })
}

/// KOM-230: with no key, the never-ending race flushes the keys after every sweep and draws, sounds and waits as before; the
/// test stops it at the 6th flush.
#[test]
fn a_race_that_never_ends_flushes_the_keys_and_changes_nothing_else() {
    let clock = noon();
    let mut input = race_keys(&clock, vec![vec![]; 5]);
    let (end, views, calls) = all_out_race(&mut input, &clock);
    assert_eq!(end, "RaceKeys: flushes ran out");
    input.assert_done();
    assert_eq!((views, calls), all_out_expected(6));
}

/// KOM-230 (`spec/departures.md` Ctrl-C during a race): Ctrl-C typed during the never-ending race ends the game at the flush
/// after that sweep, also when another key was typed before it (review round 1 B1), through the flush that ends it before a box.
#[test]
fn ctrl_c_ends_a_race_that_never_ends() {
    for before in [vec![], vec![Typed::Key(Key::Esc)]] {
        let clock = noon();
        let ctrl_c = [before.clone(), vec![Typed::CtrlC]].concat();
        let mut input = race_keys(&clock, vec![vec![], vec![], ctrl_c]);
        let (end, views, calls) = all_out_race(&mut input, &clock);
        assert_eq!(end, CTRL_C, "after {before:?}");
        input.assert_done();
        assert_eq!((views, calls), all_out_expected(3));
    }
}

/// KOM-230: no other key ends the race (review round 1 QUAL 3): Esc, Enter, `0` and F1 typed during it are dropped, and the race
/// goes on as with no key until the test stops it. What guards it is the fake: the race may only flush, and `RaceKeys` refuses
/// every read during it (`key_pressed` fails, and `next_key` and `read_line` find `keys` used up), so a race that read a key to
/// leave would fail here.
#[test]
fn another_key_does_not_end_the_race() {
    let clock = noon();
    let keys = vec![Typed::Key(Key::Esc), Typed::Key(Key::Enter), Typed::Key(Key::Char('0')), Typed::Key(Key::F(1))];
    let mut input = race_keys(&clock, vec![vec![], keys, vec![], vec![]]);
    let (end, views, calls) = all_out_race(&mut input, &clock);
    assert_eq!(end, "RaceKeys: flushes ran out");
    input.assert_done();
    assert_eq!((views, calls), all_out_expected(5));
}

/// R28: `RaceKeys` refuses a key the port never returns, a poll, a flush past its batches, and a batch never flushed.
#[test]
fn the_race_keys_fake_refuses_what_the_port_cannot_do() {
    let clock = noon();
    let message = |e: Box<dyn std::any::Any + Send>| e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap();
    for (typed, want) in [(Typed::Key(Key::Char('\u{3}')), "is a control code"), (Typed::Key(Key::F(11)), "F11 is not a key")] {
        let c = clock.clone();
        let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || race_keys(&c, vec![vec![typed]]))).err().expect("refused");
        assert!(message(e).contains(want));
    }
    let mut input = race_keys(&clock, vec![]);
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| input.key_pressed())).unwrap_err();
    assert!(message(e).contains("does not poll"));
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| race_keys(&clock, vec![]).flush())).unwrap_err();
    assert!(message(e).contains("flushes ran out"));
    let mut input = race_keys(&clock, vec![vec![], vec![Typed::CtrlC]]);
    input.flush();
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| input.assert_done())).unwrap_err();
    assert!(message(e).contains("1 batch unused"));
}
