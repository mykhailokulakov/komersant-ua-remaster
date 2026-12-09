#[allow(dead_code)]
mod support;
use app::bankruptcy::Ports;
use app::casino::{casino, Gambler};
use app::ports::*;
use domain::casino::Visit;
use domain::money::format_money;
use domain::real48::Real48;
use support::*;

struct Run {
    visit: Visit,
    views: Vec<View>,
    tones: Vec<Tone>,
    slept: Vec<u32>,
}

fn visit(roll: u16, keys: &[Key]) -> Run {
    let mut input = FakeInput::new(keys.iter().map(|k| Entry::Key(*k)).collect());
    let mut presenter = FakePresenter::default();
    let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
    let mut random = ScriptedRandom::new(&[Draw::Random { n: 10, value: roll }]);
    let mut speaker = FakeSpeaker::default();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    let (mut money, mut play_time_origin) = (Real48::from_i32(1000), 0);
    let visit = casino(&mut Gambler { money: &mut money, play_time_origin: &mut play_time_origin, sound_on: true }, &mut p).unwrap();
    input.assert_done();
    random.finish();
    Run { visit, views: presenter.views, tones: speaker.tones(), slept: clock.slept }
}

fn leaving() -> View {
    View::MessageBox { title: Line::msg("str_0db6_348c"), text: Line::msg("str_0db6_3493") }
}

fn shown(n: usize) -> Vec<View> {
    let mut v = vec![View::Casino];
    (0..n).for_each(|_| v.extend([View::CasinoFill, leaving()]));
    v
}

fn clicks(n: usize) -> (Vec<Tone>, Vec<u32>) {
    ([Tone::Sound(1000), Tone::NoSound].repeat(n), vec![2; n])
}

#[test]
fn entry_draws_roll_10_once() {
    for (roll, tries) in [(0, 11), (9, 20)] {
        let r = visit(roll, &[Key::Esc, Key::Char('1')]);
        assert_eq!(r.visit, Visit { tries_left: tries });
        assert_eq!(r.views, shown(1));
        assert_eq!((r.tones, r.slept), clicks(1));
    }
}

#[test]
fn no_returns_to_the_menu_with_the_same_tries() {
    let no = [Key::Char('0'), Key::Char('2'), Key::Char('y'), Key::Char('Д'), Key::Enter, Key::Esc];
    let mut keys: Vec<Key> = no.iter().flat_map(|&k| [Key::Esc, k]).collect();
    keys.extend([Key::Esc, Key::Char('Y')]);
    let r = visit(4, &keys);
    assert_eq!(r.visit, Visit { tries_left: 15 });
    assert_eq!(r.views, shown(7));
    assert_eq!((r.tones, r.slept), clicks(7));
}

#[test]
fn other_menu_keys_are_ignored() {
    let ignored = [Key::F(3), Key::Char('3'), Key::Char('0'), Key::F(10), Key::Enter, Key::Char('Y'), Key::Del, Key::Backspace, Key::Home];
    let keys = [ignored.as_slice(), &[Key::Esc, Key::Char('1')]].concat();
    let r = visit(0, &keys);
    assert_eq!(r.views, shown(1));
    assert_eq!((r.tones, r.slept), clicks(1));
}


struct Slot {
    visit: Visit,
    money: Real48,
    play_time_origin: i32,
    views: Vec<View>,
    cues: Vec<Tone>,
    calls: Vec<(u32, Tone)>,
    ms: u32,
}

const NOON_MS: u32 = 12 * 3_600_000;

fn noon() -> Timestamp {
    Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 }
}

fn slot(cash: Real48, sound_on: bool, entries: Vec<Entry>, draws: &[Draw]) -> Slot {
    let clock_ms = ScriptedClock::new(noon());
    let mut clock = clock_ms.clone();
    let mut input = FakeInput::new(entries);
    let mut presenter = FakePresenter::default();
    let mut random = ScriptedRandom::new(draws);
    let mut speaker = FakeSpeaker::timed(&clock_ms);
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    let (mut money, mut play_time_origin) = (cash, 100);
    let visit = casino(&mut Gambler { money: &mut money, play_time_origin: &mut play_time_origin, sound_on }, &mut p).unwrap();
    input.assert_done();
    random.finish();
    let (cues, calls): (Vec<_>, Vec<_>) = speaker.calls.iter().map(|&(ms, t)| (ms - NOON_MS, t)).partition(|&(_, t)| t == Tone::Beep);
    let cues = cues.into_iter().map(|(_, t)| t).collect();
    Slot { visit, money, play_time_origin, views: presenter.views, cues, calls, ms: clock_ms.ms() - NOON_MS }
}

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}
fn key(k: Key) -> Entry {
    Entry::Key(k)
}
fn line(s: &str) -> Entry {
    Entry::Line(s.into())
}
fn roll10(value: u16) -> Draw {
    Draw::Random { n: 10, value }
}
fn balance(x: Real48) -> View {
    View::Balance(Line::with("str_0db6_2ee9", vec![Param::Money(format_money(x, true).unwrap())]))
}
fn box_of(title: &'static str, text: &'static str) -> View {
    View::MessageBox { title: Line::msg(title), text: Line::msg(text) }
}
fn no_money() -> View {
    box_of("str_0db6_2d81", "str_0db6_2d8b")
}
fn broke() -> View {
    box_of("str_0db6_2efa", "str_0db6_2f04")
}

fn opening(reels: [u16; 3]) -> Vec<Draw> {
    [vec![roll10(5)], reels.iter().map(|&v| roll10(v)).collect()].concat()
}

fn spin_300() -> Vec<Draw> {
    let mut d = vec![Draw::Random { n: 300, value: 0 }, Draw::Random { n: 150, value: 0 }, Draw::Random { n: 150, value: 0 }];
    for k in 0..900u16 {
        d.extend([Draw::Random { n: 7, value: k % 7 }, Draw::Random { n: 14, value: k % 14 }]);
    }
    d
}

fn slot_opening(reels: [u8; 3], cash: Real48) -> Vec<View> {
    vec![View::Casino, View::CasinoFill, View::SlotMachine, View::Reels(reels), balance(cash), View::BetPrompt]
}

#[test]
fn f1_opens_the_slot_machine_and_a_zero_bet_leaves_it() {
    for f1 in [Key::F(1), Key::Char('1')] {
        let r = slot(int(1000), true, vec![key(f1), line("0"), key(Key::Char('1'))], &opening([0, 4, 9]));
        let mut want = slot_opening([1, 5, 10], int(1000));
        want.push(leaving());
        assert_eq!(r.views, want, "{f1:?}");
        assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 16 }, int(1000), 100));
        assert_eq!(r.calls, [(0, Tone::Sound(1000)), (2, Tone::NoSound)]);
    }
}

#[test]
fn a_refused_line_beeps_and_is_read_again() {
    let entries = vec![key(Key::F(1)), line("x"), line("-1"), line("2E37"), line("0"), key(Key::Char('1'))];
    let r = slot(int(1000), true, entries, &opening([0, 4, 9]));
    let mut want = slot_opening([1, 5, 10], int(1000));
    want.extend([View::LineAgain, View::LineAgain, View::LineAgain, leaving()]);
    assert_eq!(r.views, want);
    assert_eq!(r.cues, [Tone::Beep, Tone::Beep, Tone::Beep]);
}

fn loss_spin(start: [u8; 3]) -> Vec<View> {
    let mut v = vec![View::TextBackground(0)];
    let (mut reels, mut lamp) = (start, 1u8);
    for k in 0..900u16 {
        if k % 3 == 0 {
            let step = k / 3 + 1;
            reels[2] = reels[2] % 10 + 1;
            if step < 300 {
                reels[1] = reels[1] % 10 + 1;
                reels[0] = reels[0] % 10 + 1;
            }
            let previous = lamp;
            lamp = if lamp < 7 { lamp + 1 } else { 1 };
            let sparkles = [0, 1, 2].map(|i| (((k + i) % 7) as u8, ((k + i) % 14) as u8 + 2));
            v.push(View::SpinLamps { lamp, previous, sparkles });
            v.push(View::Reels(reels));
        }
    }
    v
}

#[test]
fn a_bet_equal_to_the_cash_is_taken_and_zero_cash_asks_again() {
    let draws = [opening([1, 3, 6]), spin_300()].concat();
    let entries = vec![key(Key::F(1)), line("500"), key(Key::Enter), key(Key::Enter), line("5"), key(Key::Enter), line("0"), key(Key::Char('0')), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(500), false, entries, &draws);
    let mut want = slot_opening([2, 4, 7], int(500));
    want.extend(loss_spin([2, 4, 7]));
    want.extend([View::SlotLoss, balance(int(0)), broke(), View::BetPrompt, no_money(), View::BetPrompt, leaving(), View::CasinoFill, leaving()]);
    assert_eq!(r.views, want);
    assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 15 }, int(0), 108));
}

#[test]
fn each_cancel_leaves_the_slot_bet_prompt() {
    for cash in [int(1000), int(-1)] {
        for cancel in [line("0"), line(""), line("."), key(Key::Esc)] {
            let refused = if cash == int(-1) { vec![line("5"), key(Key::Enter)] } else { vec![] };
            let entries = [vec![key(Key::F(1))], refused, vec![cancel.clone(), key(Key::Char('1'))]].concat();
            let r = slot(cash, true, entries, &opening([0, 4, 9]));
            let mut want = slot_opening([1, 5, 10], cash);
            if cash == int(-1) {
                want.extend([no_money(), View::BetPrompt]);
            }
            want.push(leaving());
            assert_eq!(r.views, want, "cash {:?}", cash.to_f64());
            assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 16 }, cash, 100), "cash {:?}", cash.to_f64());
            assert!(r.cues.is_empty());
        }
    }
}

#[test]
fn each_cancel_leaves_the_roulette_bet_prompt() {
    for cash in [int(1000), int(-1)] {
        for cancel in [line("0"), line(""), line("."), key(Key::Esc)] {
            let refused = if cash == int(-1) { vec![line("5"), key(Key::Enter)] } else { vec![] };
            let entries = [vec![key(Key::Char('2')), key(Key::Char('3')), line("7")], refused, vec![cancel.clone(), key(Key::Esc), key(Key::Char('1'))]].concat();
            let r = slot(cash, false, entries, &spins(&[]));
            let mut want = board(cash);
            want.extend([View::RouletteNumberPrompt, View::BetPrompt]);
            if cash == int(-1) {
                want.extend([no_money(), View::BetPrompt]);
            }
            want.push(balance(cash));
            want.extend(round(cash));
            want.extend([balance(cash), leaving()]);
            assert_eq!(r.views, want, "cash {:?}", cash.to_f64());
            assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 16 }, cash, 100), "cash {:?}", cash.to_f64());
        }
    }
}

#[test]
fn a_spin_draws_its_plan_then_three_pairs_a_step() {
    let mut draws = [opening([4, 0, 7]), vec![Draw::Random { n: 300, value: 2 }, Draw::Random { n: 151, value: 150 }, Draw::Random { n: 76, value: 75 }]].concat();
    for _ in 0..302 * 3 {
        draws.extend([Draw::Random { n: 7, value: 6 }, Draw::Random { n: 14, value: 13 }]);
    }
    let entries = vec![key(Key::F(1)), line("1"), key(Key::Enter), line("0"), key(Key::Char('1'))];
    let r = slot(int(10), false, entries, &draws);
    let reels: Vec<&View> = r.views.iter().filter(|v| matches!(v, View::Reels(_))).collect();
    assert_eq!((reels.len(), reels.last()), (1 + 302, Some(&&View::Reels([1, 2, 10]))));
    assert_eq!(r.views.iter().filter(|v| matches!(v, View::SpinLamps { .. })).count(), 302);
    assert!(r.views.contains(&View::SpinLamps { lamp: 2, previous: 1, sparkles: [(6, 15); 3] }));
    let win = View::SlotWin(Line::with("str_0db6_3312", vec![Param::Money(format_money(int(2), true).unwrap())]));
    let end = r.views.iter().position(|v| *v == win).expect("the win");
    assert_eq!(r.views[end..], [win, balance(int(11)), View::BetPrompt, leaving()]);
    assert_eq!(r.money, int(11));
    let (mut t, mut calls) = (0, vec![]);
    for k in 1..=302 {
        step_sound(k, 302, 152, 77, false, &mut t, &mut calls);
    }
    calls.extend([(t, Tone::NoSound), (t, Tone::Sound(1000)), (t + 2, Tone::NoSound)]);
    assert_eq!(r.calls, calls);
}

#[test]
fn with_no_tries_left_the_bouncer_ends_the_visit() {
    let mut draws = vec![roll10(0)];
    let mut entries = vec![key(Key::Char('2'))];
    for _ in 0..11 {
        draws.push(Draw::Random { n: 200, value: 0 });
        entries.extend([key(Key::Char('3')), line("0"), line("1")]);
    }
    draws.extend([roll10(0), roll10(0), roll10(0)]);
    entries.extend([key(Key::Esc), key(Key::Esc), key(Key::F(1)), key(Key::Enter)]);
    let r = slot(int(1000), false, entries, &draws);
    assert_eq!(r.visit, Visit { tries_left: 0 });
    let bouncer = box_of("str_0db6_2d55", "str_0db6_2d5e");
    assert_eq!(r.views[r.views.len() - 5..], [View::CasinoFill, View::SlotMachine, View::Reels([1, 1, 1]), balance(int(989)), bouncer]);
    assert_eq!(r.views.iter().filter(|v| **v == leaving()).count(), 1);
}

fn step_sound(k: u16, n: u16, a: u16, b: u16, sound_on: bool, t: &mut u32, calls: &mut Vec<(u32, Tone)>) {
    if sound_on {
        calls.push((*t, Tone::Sound(n + 40 - k)));
    }
    *t += if k % 2 == 1 { 2 } else { 4 };
    calls.push((*t, Tone::NoSound));
    *t += u32::from(k / 10 + 8) + if k == a { 25 } else { 0 } + if k == b { 50 } else { 0 };
}

#[test]
fn the_reel_ticks_and_the_loss_siren_follow_sound_on() {
    for sound_on in [true, false] {
        let draws = [opening([1, 3, 6]), spin_300()].concat();
        let poll = if sound_on { vec![Entry::Timeout] } else { vec![] };
        let entries = [vec![key(Key::F(1)), line("100")], poll, vec![key(Key::Enter), line("0"), key(Key::Char('1'))]].concat();
        let r = slot(int(500), sound_on, entries, &draws);
        let (mut t, mut calls) = (0, vec![]);
        for k in 1..=300 {
            step_sound(k, 300, 300, 300, sound_on, &mut t, &mut calls);
        }
        for _ in 0..if sound_on { 2 } else { 0 } {
            calls.extend((500..=2500).map(|hz| (t, Tone::Sound(hz))));
            t += 20;
            calls.push((t, Tone::NoSound));
            t += 40;
        }
        calls.push((t, Tone::NoSound));
        calls.extend([(t, Tone::Sound(1000)), (t + 2, Tone::NoSound)]);
        assert_eq!(r.calls, calls, "sound_on {sound_on}");
        assert_eq!((r.ms, r.money), (t + 2, int(400)));
        assert!(r.views.contains(&View::SlotLoss));
    }
}

#[test]
fn the_win_tune_follows_sound_on() {
    for sound_on in [true, false] {
        let draws = [opening([0, 0, 9]), spin_300()].concat();
        let entries = vec![key(Key::F(1)), line("2"), key(Key::Enter), line("0"), key(Key::Char('1'))];
        let r = slot(int(10), sound_on, entries, &draws);
        let (mut t, mut calls) = (0, vec![]);
        for k in 1..=300 {
            step_sound(k, 300, 300, 300, sound_on, &mut t, &mut calls);
        }
        if sound_on {
            for (k, hz) in (1..).zip([433, 469, 508, 550, 595, 644]) {
                calls.push((t, Tone::Sound(hz)));
                t += 200 - 10 * k;
                calls.push((t, Tone::NoSound));
                t += 40 - 2 * k;
            }
            for hz in (400..=644).rev() {
                calls.push((t, Tone::Sound(hz)));
                t += 1;
            }
            calls.push((t, Tone::NoSound));
        }
        calls.push((t, Tone::NoSound));
        calls.extend([(t, Tone::Sound(1000)), (t + 2, Tone::NoSound)]);
        assert_eq!(r.calls, calls, "sound_on {sound_on}");
        assert_eq!(r.money, int(2008));
        let win = View::SlotWin(Line::with("str_0db6_3312", vec![Param::Money(format_money(int(2000), true).unwrap())]));
        assert!(r.views.contains(&win));
    }
}


fn spins(values: &[u16]) -> Vec<Draw> {
    [vec![roll10(5)], values.iter().map(|&value| Draw::Random { n: 200, value }).collect()].concat()
}

fn ball_steps(from: u8, n: u16) -> Vec<View> {
    (1..=n).map(|k| View::RouletteCell(((u16::from(from) + k) % 36) as u8)).collect()
}

fn round(cash: Real48) -> Vec<View> {
    vec![View::TextBackground(1), balance(cash), View::RouletteAsk]
}

fn board(cash: Real48) -> Vec<View> {
    [vec![View::Casino, View::CasinoFill, View::RouletteBoard], round(cash)].concat()
}

#[test]
fn f2_and_2_open_the_roulette_and_esc_leaves_it() {
    for f2 in [Key::F(2), Key::Char('2')] {
        let r = slot(int(1000), true, vec![key(f2), key(Key::Esc), key(Key::Char('1'))], &spins(&[]));
        let mut want = board(int(1000));
        want.extend([balance(int(1000)), leaving()]);
        assert_eq!(r.views, want, "{f2:?}");
        assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 16 }, int(1000), 100));
    }
}

#[test]
fn a_closing_f2_or_2_after_a_slot_result_opens_the_roulette() {
    for (close, opens) in [(Key::F(2), true), (Key::Char('2'), true), (Key::Char('1'), false), (Key::Enter, false)] {
        let draws = [opening([1, 3, 6]), spin_300()].concat();
        let entries = [vec![key(Key::F(1)), line("100"), key(close), line("0")], if opens { vec![key(Key::Esc)] } else { vec![] }, vec![key(Key::Char('1'))]].concat();
        let r = slot(int(500), false, entries, &draws);
        let end = r.views.iter().rposition(|v| *v == View::BetPrompt).unwrap() + 1;
        let mut want = if opens { [vec![View::RouletteBoard], round(int(400)), vec![balance(int(400))]].concat() } else { vec![] };
        want.push(leaving());
        assert_eq!(r.views[end..], want, "{close:?}");
    }
}

#[test]
fn a_refused_bets_box_key_2_then_0_opens_the_roulette() {
    let entries = vec![key(Key::F(1)), line("600"), key(Key::Char('2')), line("0"), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(500), false, entries, &opening([0, 4, 9]));
    let mut want = slot_opening([1, 5, 10], int(500));
    want.extend([no_money(), View::BetPrompt, View::RouletteBoard]);
    want.extend(round(int(500)));
    want.extend([balance(int(500)), leaving()]);
    assert_eq!(r.views, want);
}

#[test]
fn a_roulette_spin_adds_its_time() {
    let entries = vec![key(Key::Char('2')), key(Key::Char('3')), line("19"), line("10"), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(1000), false, entries, &spins(&[0]));
    let mut want = board(int(1000));
    want.extend([View::RouletteNumberPrompt, View::BetPrompt]);
    want.extend(ball_steps(35, 200));
    want.push(balance(int(1350)));
    want.extend(round(int(1350)));
    want.extend([balance(int(1350)), leaving()]);
    assert_eq!(r.views, want);
    assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 15 }, int(1350), 111));
}

#[test]
fn the_ball_ticks_and_the_2000_hz_tone_is_not_gated() {
    for sound_on in [true, false] {
        let entries = vec![key(Key::Char('2')), key(Key::Char('1')), key(Key::Char('0')), line("10"), key(Key::Esc), key(Key::Char('1'))];
        let r = slot(int(1000), sound_on, entries, &spins(&[0]));
        let (mut t, mut calls) = (0, vec![]);
        for k in 1..=200u32 {
            if sound_on {
                calls.push((t, Tone::Sound(100)));
            }
            t += 2;
            calls.push((t, Tone::NoSound));
            t += k / 2;
        }
        calls.push((t, Tone::Sound(2000)));
        t += 1000;
        calls.push((t, Tone::NoSound));
        calls.extend([(t, Tone::Sound(1000)), (t + 2, Tone::NoSound)]);
        assert_eq!(r.calls, calls, "sound_on {sound_on}");
        assert_eq!((r.ms, r.money), (t + 2, int(990)));
        assert!(r.views.contains(&View::RouletteColour { black: false }));
    }
}

#[test]
fn the_answers_are_digits_and_a_zero_bet_spins_nothing() {
    let entries = vec![
        key(Key::Char('2')),
        key(Key::Char('0')), key(Key::Char('4')), key(Key::Char('1')), key(Key::Char('3')), key(Key::F(1)), key(Key::Char('1')), line("0"),
        key(Key::F(2)), key(Key::Char('2')), key(Key::Char('1')), line("0"),
        key(Key::Char('2')), key(Key::Char('0')), line("0"),
        key(Key::Char('1')), key(Key::Esc),
        key(Key::Char('1')),
    ];
    let r = slot(int(1000), true, entries, &spins(&[]));
    let mut want = board(int(1000));
    want.extend([View::RouletteEcho(MessageId("str_0db6_3414")), View::RouletteColour { black: true }, View::BetPrompt, balance(int(1000))]);
    want.extend(round(int(1000)));
    want.extend([View::RouletteEcho(MessageId("str_0db6_344c")), View::RouletteEcho(MessageId("str_0db6_3458")), View::BetPrompt, balance(int(1000))]);
    want.extend(round(int(1000)));
    want.extend([View::RouletteEcho(MessageId("str_0db6_344c")), View::RouletteEcho(MessageId("str_0db6_3453")), View::BetPrompt, balance(int(1000))]);
    want.extend(round(int(1000)));
    want.extend([View::RouletteEcho(MessageId("str_0db6_3414")), balance(int(1000)), leaving()]);
    assert_eq!(r.views, want);
    assert_eq!(r.visit, Visit { tries_left: 16 });
}

#[test]
fn the_ball_goes_on_from_where_it_stopped() {
    let entries = vec![key(Key::Char('2')), key(Key::Char('2')), key(Key::Char('1')), line("10"), key(Key::Char('2')), key(Key::Char('0')), line("10"), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(1000), false, entries, &spins(&[0, 0]));
    let cells: Vec<&View> = r.views.iter().filter(|v| matches!(v, View::RouletteCell(_))).collect();
    let want = [ball_steps(35, 200), ball_steps(19, 200)].concat();
    assert_eq!(cells, want.iter().collect::<Vec<_>>());
    assert_eq!(r.money, int(1000));
}

#[test]
fn a_refused_number_beeps_and_is_read_again() {
    let entries = vec![key(Key::Char('2')), key(Key::Char('3')), line("36"), line("-1"), line("x"), line("0"), line("0"), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(1000), true, entries, &spins(&[]));
    let mut want = board(int(1000));
    want.extend([View::RouletteNumberPrompt, View::LineAgain, View::LineAgain, View::LineAgain, View::BetPrompt, balance(int(1000))]);
    want.extend(round(int(1000)));
    want.extend([balance(int(1000)), leaving()]);
    assert_eq!(r.views, want);
    assert_eq!(r.cues, [Tone::Beep; 3]);
}

#[test]
fn zero_cash_still_reads_a_bet_kind_then_leaves() {
    let entries = vec![key(Key::Char('2')), key(Key::Enter), key(Key::Char('3')), line("5"), key(Key::Enter), key(Key::Char('1'))];
    let r = slot(int(0), false, entries, &spins(&[]));
    let want = vec![
        View::Casino, View::CasinoFill, View::RouletteBoard, View::TextBackground(1), balance(int(0)), broke(), View::RouletteAsk,
        View::RouletteNumberPrompt, balance(int(0)), broke(), leaving(),
    ];
    assert_eq!(r.views, want);
    assert_eq!(r.visit, Visit { tries_left: 16 });
}

#[test]
fn with_no_tries_left_the_bouncer_ends_the_roulette() {
    let mut entries = vec![key(Key::Char('2'))];
    for _ in 0..11 {
        entries.extend([key(Key::Char('3')), line("1"), line("1")]);
    }
    entries.extend([key(Key::Char('3')), line("1"), key(Key::Enter)]);
    let draws = [vec![roll10(0)], vec![Draw::Random { n: 200, value: 0 }; 11]].concat();
    let r = slot(int(1000), false, entries, &draws);
    assert_eq!(r.visit, Visit { tries_left: 0 });
    let n = r.views.len();
    assert_eq!(r.views[n - 3..], [View::RouletteAsk, View::RouletteNumberPrompt, box_of("str_0db6_2d55", "str_0db6_2d5e")]);
    assert!(!r.views.contains(&leaving()));
}
