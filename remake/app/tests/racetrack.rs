#[allow(dead_code)]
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
const NOON_MS: u32 = 43_200_000;

fn bytes(hex: &str) -> Real48 {
    let b: Vec<u8> = (0..6).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    Real48::from_bytes(b.try_into().unwrap())
}

fn field_draws() -> Vec<Draw> {
    let u = Draw::Real(random_real_of(0xDEAD_BEEF));
    let r = |value| Draw::Random { n: 12, value };
    vec![u, r(2), u, r(2), r(6), u, r(0), u, r(11)]
}
const HORSES: [&str; 4] = ["ds_0296", "ds_02c6", "ds_027e", "ds_0302"];
const WIN: &str = "890ae0cd7934";
const CASH_AFTER_WIN: &str = "8b0378739e1d";

struct Race {
    money: Real48,
    play_time_origin: i32,
    views: Vec<View>,
    cues: Vec<Tone>,
    calls: Vec<(u32, Tone)>,
    flushes: usize,
}

fn run(sound_on: bool, lane: char, lines: &[&str]) -> Race {
    let clock = ScriptedClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut script = vec![Entry::Key(Key::Char(lane))];
    for line in lines {
        script.push(Entry::Line(line.to_string()));
        if *line == "2000" {
            script.push(Entry::Key(Key::Enter));
        }
    }
    script.push(Entry::Key(Key::Enter));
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
    let (cues, calls): (Vec<_>, Vec<_>) = speaker.calls.into_iter().partition(|&(_, t)| t == Tone::Beep);
    let cues = cues.into_iter().map(|(_, t)| t).collect();
    Race { money, play_time_origin, views: presenter.views, cues, calls, flushes: input.flushes }
}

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
        assert_eq!(r.flushes, 268);
    }
}

#[test]
fn a_lost_race_keeps_the_stake() {
    let r = run(true, '2', &["100"]);
    assert_eq!(r.views[1], View::RaceChoice { horse: MessageId(HORSES[1]) });
    assert_eq!(r.views.last(), Some(&View::MessageBox { title: Line::msg("str_0db6_2248"), text: Line::msg("str_0db6_224d") }));
    assert_eq!(r.money, Real48::from_i32(900));
}

#[test]
fn the_bet_is_read_again_until_the_cash_covers_it() {
    let r = run(true, '1', &["2000", "x", "100"]);
    let short = View::MessageBox { title: Line::msg("str_0db6_2180"), text: Line::msg("str_0db6_218a") };
    let want = [View::RaceBetPrompt, short, View::RaceBetPrompt, View::LineAgain, View::RaceTrack];
    assert_eq!(r.views[2..7], want);
    assert_eq!(r.cues, vec![Tone::Beep]);
    assert_eq!(r.money.to_bytes(), bytes(CASH_AFTER_WIN).to_bytes());
}

#[test]
fn an_all_in_bet_is_taken() {
    let r = run(true, '2', &["1000"]);
    assert_eq!(r.views[2..4], [View::RaceBetPrompt, View::RaceTrack]);
    assert_eq!(r.views.last(), Some(&View::MessageBox { title: Line::msg("str_0db6_2248"), text: Line::msg("str_0db6_224d") }));
    assert_eq!(r.money, Real48::ZERO);
}

#[test]
fn each_cancel_leaves_the_bet_prompt() {
    let half = Real48::from_i32(1).div(Real48::from_i32(2)).unwrap();
    for cash in [Real48::from_i32(1000), half] {
        for cancel in [Entry::Line("0".into()), Entry::Line("".into()), Entry::Line(".".into()), Entry::Key(Key::Esc)] {
            let refused = if cash == half { vec![Entry::Line("1".into()), Entry::Key(Key::Enter)] } else { vec![] };
            let mut input = FakeInput::new([vec![Entry::Key(Key::Char('1'))], refused, vec![cancel]].concat());
            let mut presenter = FakePresenter::default();
            let mut clock = noon();
            let mut random = ScriptedRandom::new(&field_draws());
            let mut speaker = FakeSpeaker::default();
            let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
            let (mut money, mut origin) = (cash, 100);
            racetrack(&mut Gambler { money: &mut money, play_time_origin: &mut origin, sound_on: true }, &mut p).unwrap();
            input.assert_done();
            random.finish();
            let mut want = vec![View::RaceChoice { horse: MessageId(HORSES[0]) }, View::RaceBetPrompt];
            if cash == half {
                want.extend([View::MessageBox { title: Line::msg("str_0db6_2180"), text: Line::msg("str_0db6_218a") }, View::RaceBetPrompt]);
            }
            assert_eq!(presenter.views[1..], want, "cash {:?}", cash.to_f64());
            assert_eq!((money, origin), (cash, 100));
            let clicks = if cash == half { 2 } else { 0 };
            assert_eq!(speaker.calls.len(), clicks);
        }
    }
}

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

fn all_out_draws() -> Vec<Draw> {
    let zero = Draw::Real(random_real_of(0));
    let stop = [zero, Draw::Random { n: 2, value: 0 }, zero];
    let mut d = [stop, stop, stop, stop].concat();
    d.extend([0, 1, 2, 0].map(|value| Draw::Random { n: 3, value }));
    d
}

#[derive(Clone, Copy, Debug)]
enum Typed {
    Key(Key),
    CtrlC,
}
const CTRL_C: &str = "Ctrl-C: the terminal is restored and the game ends with 130";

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

fn race_keys(clock: &ScriptedClock, typed: Vec<Vec<Typed>>, then: &[Key]) -> RaceKeys {
    let keys = [vec![Entry::Key(Key::Char('1')), Entry::Line("100".into())], then.iter().map(|k| Entry::Key(*k)).collect()].concat();
    RaceKeys::new(FakeInput::timed(keys, clock), typed)
}

fn all_out_race(input: &mut dyn PlayerInput, clock: &ScriptedClock, draws: &[Draw]) -> (Option<String>, Vec<View>, Vec<(u32, Tone)>, Real48) {
    let mut presenter = FakePresenter::default();
    let mut random = ScriptedRandom::new(&[field_draws(), draws.to_vec()].concat());
    let mut speaker = FakeSpeaker::timed(clock);
    let mut c = clock.clone();
    let mut money = Real48::from_i32(1000);
    let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut p = Ports { presenter: &mut presenter, input, clock: &mut c, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        let mut origin = 100;
        racetrack(&mut Gambler { money: &mut money, play_time_origin: &mut origin, sound_on: true }, &mut p).unwrap();
    }))
    .err()
    .map(|e| e.downcast_ref::<String>().cloned().unwrap_or_default());
    random.finish();
    let track = presenter.views.iter().position(|v| *v == View::RaceTrack).expect("the track line is drawn");
    (end, presenter.views.split_off(track + 1), speaker.calls, money)
}

fn all_out_expected(sweeps: u32) -> (Vec<View>, Vec<(u32, Tone)>) {
    let horse = |lane: usize| MessageId(HORSES[lane - 1]);
    let mut views: Vec<View> = (1..=4).map(|lane| View::RaceMarker { lane, col: 1 }).collect();
    if sweeps >= 2 {
        for (lane, mishap) in [(1, "ds_030e"), (2, "ds_0322"), (3, "ds_0336"), (4, "ds_030e")] {
            views.push(View::RaceMishap { horse: horse(lane), mishap: MessageId(mishap) });
        }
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

#[test]
fn a_race_with_every_horse_out_ends_with_the_stake_lost() {
    let typed = [Typed::Key(Key::Esc), Typed::Key(Key::Enter), Typed::Key(Key::Char('0')), Typed::Key(Key::F(1))];
    for during in [vec![], typed.to_vec()] {
        let clock = noon();
        let mut input = race_keys(&clock, vec![during.clone(), vec![]], &[Key::Enter]);
        let (end, views, calls, money) = all_out_race(&mut input, &clock, &all_out_draws());
        assert_eq!(end, None, "{during:?}");
        input.assert_done();
        let (mut want_views, mut want_calls) = all_out_expected(2);
        want_views.push(View::MessageBox { title: Line::msg("str_0db6_2248"), text: Line::msg("str_0db6_224d") });
        let ms = want_calls.last().unwrap().0 + 4 * 10;
        want_calls.extend([(ms, Tone::Sound(1000)), (ms + 2, Tone::NoSound)]);
        assert_eq!((views, calls, money), (want_views, want_calls, Real48::from_i32(900)), "{during:?}");
    }
}

#[test]
fn ctrl_c_ends_the_game_during_a_race() {
    for before in [vec![], vec![Typed::Key(Key::Esc)]] {
        let clock = noon();
        let ctrl_c = [before.clone(), vec![Typed::CtrlC]].concat();
        let mut input = race_keys(&clock, vec![ctrl_c], &[]);
        let (end, views, calls, _) = all_out_race(&mut input, &clock, &all_out_draws()[..12]);
        assert_eq!(end.as_deref(), Some(CTRL_C), "after {before:?}");
        input.assert_done();
        assert_eq!((views, calls), all_out_expected(1));
    }
}

#[test]
fn the_race_keys_fake_refuses_what_the_port_cannot_do() {
    let clock = noon();
    let message = |e: Box<dyn std::any::Any + Send>| e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap();
    for (typed, want) in [(Typed::Key(Key::Char('\u{3}')), "is a control code"), (Typed::Key(Key::F(11)), "F11 is not a key")] {
        let c = clock.clone();
        let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || race_keys(&c, vec![vec![typed]], &[]))).err().expect("refused");
        assert!(message(e).contains(want));
    }
    let mut input = race_keys(&clock, vec![], &[]);
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| input.key_pressed())).unwrap_err();
    assert!(message(e).contains("does not poll"));
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| race_keys(&clock, vec![], &[]).flush())).unwrap_err();
    assert!(message(e).contains("flushes ran out"));
    let mut input = race_keys(&clock, vec![vec![], vec![Typed::CtrlC]], &[]);
    input.flush();
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| input.assert_done())).unwrap_err();
    assert!(message(e).contains("1 batch unused"));
}
