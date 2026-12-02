//! KOM-173 (CS1): the casino's window, menu and leaving (`spec/casino.md` C1, C2, C13) through `casino` with the port fakes,
//! test cases 1 and 3. Outside the slot machine `casino`'s only tone is the leaving box's click (`MessageBox` 0DB6:0AB2-0AC4, not
//! gated); no `Sound` or `Delay` is called in 0DB6:34CC-3535, 3A06-3A0D or 3F8A-3FB1.
//! KOM-178 (CS2): the slot machine (C3 to C8, CF2, CF3), test cases 1 to 6 at the use case's level.
//! KOM-180 (CS3): the roulette (C9 to C12, CF1), test cases 3 to 5 at the use case's level.
#[allow(dead_code)] // the shared fakes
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

/// Runs a visit with the tries' `Roll(10)` at `roll` and `keys`, every key and draw used, cash 1000 and the sound on.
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

/// The views of the window and `n` rounds of fill and leaving box.
fn shown(n: usize) -> Vec<View> {
    let mut v = vec![View::Casino];
    (0..n).for_each(|_| v.extend([View::CasinoFill, leaving()]));
    v
}

/// `n` clicks: 1000 Hz for 2 ms, then off.
fn clicks(n: usize) -> (Vec<Tone>, Vec<u32>) {
    ([Tone::Sound(1000), Tone::NoSound].repeat(n), vec![2; n])
}

/// KOM-173 case 1 (C1): Esc then `1` draws `Roll(10)` once, after the one window; the tries are `Roll(10) + 10`.
#[test]
fn entry_draws_roll_10_once() {
    for (roll, tries) in [(0, 11), (9, 20)] {
        let r = visit(roll, &[Key::Esc, Key::Char('1')]);
        assert_eq!(r.visit, Visit { tries_left: tries });
        assert_eq!(r.views, shown(1));
        assert_eq!((r.tones, r.slept), clicks(1));
    }
}

/// KOM-173 case 3 (C13, DR-3 N6): every key but `1` and Latin `Y` at «Вы уже уходите? [1 - Да]» is no, and goes back to the
/// menu's key read (0DB6:3516) with the same tries: no new window, no new draw. `2` is no here (a digit answer, R36), as are a
/// Latin `y`, «Д», Enter and Esc. `Y` then leaves. Seven rounds, seven clicks.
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

/// C2: keys other than Esc, F1 and F2 (set 0DB6:323B), as `command_key` maps them, are read and ignored: no view, no draw, no tone.
/// `0` is F10 and `3` is F3 there, ⌫ is Del.
#[test]
fn other_menu_keys_are_ignored() {
    let ignored = [Key::F(3), Key::Char('3'), Key::Char('0'), Key::F(10), Key::Enter, Key::Char('Y'), Key::Del, Key::Backspace, Key::Home];
    let keys = [ignored.as_slice(), &[Key::Esc, Key::Char('1')]].concat();
    let r = visit(0, &keys);
    assert_eq!(r.views, shown(1));
    assert_eq!((r.tones, r.slept), clicks(1));
}

// ---- KOM-178 (CS2): the slot machine ----

/// What a slot run ends with.
struct Slot {
    visit: Visit,
    money: Real48,
    play_time_origin: i32,
    views: Vec<View>,
    cues: Vec<SoundCue>,
    /// Each `Speaker` call with the virtual milliseconds since the visit began.
    calls: Vec<(u32, Tone)>,
    /// The virtual milliseconds at the end.
    ms: u32,
}

const NOON_MS: u32 = 12 * 3_600_000;

fn noon() -> Timestamp {
    Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 }
}

/// Runs a visit with cash `cash`, play time 100, the script `entries` and the draws `draws`, every entry and draw used, on a
/// virtual clock that only the delays move.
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
    let calls = speaker.calls.iter().map(|&(ms, t)| (ms - NOON_MS, t)).collect();
    Slot { visit, money, play_time_origin, views: presenter.views, cues: presenter.cues, calls, ms: clock_ms.ms() - NOON_MS }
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

/// The visit's tries roll (5, so 16 tries) and the reels' three `Roll(10)`s.
fn opening(reels: [u16; 3]) -> Vec<Draw> {
    [vec![roll10(5)], reels.iter().map(|&v| roll10(v)).collect()].concat()
}

/// A 300-step spin (`Random(300)`, `Random(150)`, `Random(150)` all 0, so `a = b = 300`) and its 300 × 3 sparkle pairs, each
/// `Random(7)` then `Random(14)` (C6, `SpinAnimation` 0DB6:2BD9-2C05).
fn spin_300() -> Vec<Draw> {
    let mut d = vec![Draw::Random { n: 300, value: 0 }, Draw::Random { n: 150, value: 0 }, Draw::Random { n: 150, value: 0 }];
    for k in 0..900u16 {
        d.extend([Draw::Random { n: 7, value: k % 7 }, Draw::Random { n: 14, value: k % 14 }]);
    }
    d
}

/// The views from F1 to the first bet prompt with cash `cash` and reels `reels`.
fn slot_opening(reels: [u8; 3], cash: Real48) -> Vec<View> {
    vec![View::Casino, View::CasinoFill, View::SlotMachine, View::Reels(reels), balance(cash), View::BetPrompt]
}

/// F1 (and `1`, R36) opens the slot machine (C5): the window, the reels, the balance and the bet prompt. A bet of 0 ends it
/// (0DB6:39EB-3A01) and the croupier asks (C13). The 0 used a try (C3, 0DB6:2EDF) and took nothing; no tone but the click.
#[test]
fn f1_opens_the_slot_machine_and_a_zero_bet_leaves_it() {
    for f1 in [Key::F(1), Key::Char('1')] {
        let r = slot(int(1000), true, vec![key(f1), line("0"), key(Key::Char('1'))], &opening([0, 4, 9]));
        let mut want = slot_opening([1, 5, 10], int(1000));
        want.push(leaving());
        assert_eq!(r.views, want, "{f1:?}");
        assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 15 }, int(1000), 100));
        assert_eq!(r.calls, [(0, Tone::Sound(1000)), (2, Tone::NoSound)]);
    }
}

/// C3 through the shared line read (`read_real_in_range`, 0DB6:02D8): a line `Val` refuses, a negative one and one above the
/// upper bound (2E37 > 1.7000000000007894e+37) are each refused with a `Beep` and `LineAgain`, with no box; the prompt is not
/// drawn again.
#[test]
fn a_refused_line_beeps_and_is_read_again() {
    let entries = vec![key(Key::F(1)), line("x"), line("-1"), line("2E37"), line("0"), key(Key::Char('1'))];
    let r = slot(int(1000), true, entries, &opening([0, 4, 9]));
    let mut want = slot_opening([1, 5, 10], int(1000));
    want.extend([View::LineAgain, View::LineAgain, View::LineAgain, leaving()]);
    assert_eq!(r.views, want);
    assert_eq!(r.cues, [SoundCue::Beep, SoundCue::Beep, SoundCue::Beep]);
}

/// The loss's views: the spin's background, 300 steps of lamps and reels, then «ВЫ ПРОИГРАЛИ!».
fn loss_spin(start: [u8; 3]) -> Vec<View> {
    let mut v = vec![View::TextBackground(0)];
    let (mut reels, mut lamp) = (start, 1u8);
    for k in 0..900u16 {
        if k % 3 == 0 {
            // the reels as the listing turns them: right always, middle and left while k < 300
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

/// KOM-178 case 1 (CF2) and case 5 (C4, Q3 (a)): a bet equal to the cash, 500 of 500, is taken; the spin ends on 1, 3, 7 (no
/// pair, no `$`), a loss; the key is read; the balance is 0, so the secretary's box shows. The slot loop does not read `leave`
/// (0DB6:39EB-3A01), so the bet prompt comes again; with no cash only a 0 passes, and it goes to the croupier (C13), whose «no»
/// returns to the menu with the visit going on. The spin adds `Round(7680 / 1000.0) = 8` s to the play time (C6).
#[test]
fn a_bet_equal_to_the_cash_is_taken_and_zero_cash_asks_again() {
    let draws = [opening([1, 3, 6]), spin_300()].concat();
    let entries = vec![key(Key::F(1)), line("500"), key(Key::Enter), key(Key::Enter), line("5"), key(Key::Enter), line("0"), key(Key::Char('0')), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(500), false, entries, &draws);
    let mut want = slot_opening([2, 4, 7], int(500));
    want.extend(loss_spin([2, 4, 7]));
    want.extend([View::SlotLoss, balance(int(0)), broke(), View::BetPrompt, no_money(), View::BetPrompt, leaving(), View::CasinoFill, leaving()]);
    assert_eq!(r.views, want);
    assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 14 }, int(0), 108));
}

/// KOM-178 case 2 (CF3, R22 item 3): with cash -1.0 every bet is refused with «У Вас нет столько денег!», 0 included, and the
/// prompt comes back; nothing leads out, so the script runs out of keys (the soft lock, reproduced).
#[test]
fn with_negative_cash_no_bet_passes() {
    let entries = vec![key(Key::F(1)), line("0"), key(Key::Esc), line("5"), key(Key::Char('1')), line("0")];
    let draws = opening([0, 4, 9]);
    let run = std::panic::catch_unwind(|| slot(int(-1), true, entries, &draws));
    let message = run.err().and_then(|e| e.downcast_ref::<String>().cloned()).unwrap_or_default();
    assert!(message.contains("keys ran out after 6 entries"), "{message}");
}

/// KOM-178 case 3 (C6): the draws of one spin are `Random(300)`, `Random(n div 2)`, `Random(a div 2)`, then per step three pairs
/// `Random(7)`, `Random(14)`; `ScriptedRandom` refuses any other order or bound. Here `n = 302`, `a = 302 - 150 = 152` and
/// `b = 152 - 75 = 77`. From 5, 1, 8 the left reel turns 76 times, the middle 151 and the right 302, each `(v - 1 + m) mod 10 + 1`:
/// 1, 2, 10, one `$` and no pair, a win of 2.0 (C7 row 4). The bet of 1 is paid back twice: 10 - 1 + 2 = 11.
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
    // a = 152 and b = 77 differ, so the 25 ms after step a and the 50 ms after step b each sit after their own step
    let (mut t, mut calls) = (0, vec![]);
    for k in 1..=302 {
        step_sound(k, 302, 152, 77, false, &mut t, &mut calls);
    }
    calls.extend([(t, Tone::NoSound), (t, Tone::Sound(1000)), (t + 2, Tone::NoSound)]);
    assert_eq!(r.calls, calls);
}

/// C3: with no tries left `AskBet` shows the bouncer's box and the casino is left at once, with no leaving question. Roll 0 gives
/// 11 tries: eleven bets of 0, each after F1 opens the slot machine again with three new reels and each followed by a «no» to
/// the croupier; then F1 and the bouncer.
#[test]
fn with_no_tries_left_the_bouncer_ends_the_visit() {
    let mut draws = vec![roll10(0)];
    let mut entries = vec![];
    for _ in 0..11 {
        draws.extend([roll10(0), roll10(0), roll10(0)]);
        entries.extend([key(Key::F(1)), line("0"), key(Key::Esc)]);
    }
    draws.extend([roll10(0), roll10(0), roll10(0)]);
    entries.extend([key(Key::F(1)), key(Key::Enter)]);
    let r = slot(int(1000), true, entries, &draws);
    assert_eq!(r.visit, Visit { tries_left: 0 });
    let bouncer = box_of("str_0db6_2d55", "str_0db6_2d5e");
    assert_eq!(r.views[r.views.len() - 5..], [View::CasinoFill, View::SlotMachine, View::Reels([1, 1, 1]), balance(int(1000)), bouncer]);
    assert_eq!(r.views.iter().filter(|v| **v == leaving()).count(), 11);
}

/// One spin step's speaker calls and delays as the listing orders them (0DB6:3742-37A8), on a clock at `t`.
fn step_sound(k: u16, n: u16, a: u16, b: u16, sound_on: bool, t: &mut u32, calls: &mut Vec<(u32, Tone)>) {
    if sound_on {
        calls.push((*t, Tone::Sound(n + 40 - k)));
    }
    *t += if k % 2 == 1 { 2 } else { 4 };
    calls.push((*t, Tone::NoSound));
    *t += u32::from(k / 10 + 8) + if k == a { 25 } else { 0 } + if k == b { 50 } else { 0 };
}

/// KOM-178 case 6, the loss (C8): with the sound on each step ticks at `n + 40 - k` Hz for 2 or 4 ms (0DB6:3742-3773), then the
/// siren sweeps 500 to 2500 Hz with no delay, 20 ms, off, 40 ms (0DB6:3851-388F) until a key waits: here the first poll finds
/// none and the second one, so the siren runs twice. The key is read, `NoSound` (0DB6:3982), the
/// secretary's box is not shown (cash 500 - 100 > 0). With the sound off the ticks, the siren and its polls are gone; the
/// `NoSound` calls and every delay stay. Times on a virtual clock.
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
        calls.extend([(t, Tone::Sound(1000)), (t + 2, Tone::NoSound)]); // the croupier's click
        assert_eq!(r.calls, calls, "sound_on {sound_on}");
        assert_eq!((r.ms, r.money), (t + 2, int(400)));
        assert!(r.views.contains(&View::SlotLoss));
    }
}

/// KOM-178 case 6, the win (C8): `$$$` (from 1, 1, 10 the left and middle reels turn 299 times and the right 300) pays 1000:1,
/// and with the sound on the tune plays (0DB6:38F0-3976): six notes from 400, each `n + n div 12` (433, 469, 508, 550, 595,
/// 644), `200 - 10k` ms on and `40 - 2k` ms off, then 644 down to 400 Hz at 1 ms each and off. With the sound off no note.
/// The bet of 2 comes back 2000 times: 10 - 2 + 2000.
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

// ---- KOM-180 (CS3): the roulette ----

/// The tries' roll (5, so 16 tries) and one `Random(200)` per spin, each `200 + v` steps.
fn spins(values: &[u16]) -> Vec<Draw> {
    [vec![roll10(5)], values.iter().map(|&value| Draw::Random { n: 200, value }).collect()].concat()
}

/// The ball's cells from `from` over `n` steps, 35 followed by 0 (C12).
fn ball_steps(from: u8, n: u16) -> Vec<View> {
    (1..=n).map(|k| View::RouletteCell(((u16::from(from) + k) % 36) as u8)).collect()
}

/// One round's opening views with cash `cash`: background 1, the balance, the bet row (0DB6:3AEE-3B25).
fn round(cash: Real48) -> Vec<View> {
    vec![View::TextBackground(1), balance(cash), View::RouletteAsk]
}

/// The views of the menu's F2, the board and the first round's opening.
fn board(cash: Real48) -> Vec<View> {
    [vec![View::Casino, View::CasinoFill, View::RouletteBoard], round(cash)].concat()
}

/// C9 with R36: the menu's F2, and `2`, open the roulette: the board, then the first round's balance and bet row. Esc at the bet
/// kind sets `leave`; the balance is shown once more (0DB6:3F7D) and the croupier asks (C13).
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

/// KOM-180 case 4 (C9, R36): a slot result closed with F2 or with `2`, then a bet of 0, opens the roulette; the C8 read takes no
/// digit as an answer, so `2` is F2 at the C9 test. Closed with `1` (F1) or Enter, the croupier asks instead.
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

/// C9: a refused bet's box key is `last_key` too (0DB6:2E5B): `2` there, then a bet of 0, opens the roulette.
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

/// KOM-180 case 3 (C12, CF1): a number bet of 10 on 19. `Random(200)` 0 makes 200 steps from 35, so the ball stops at
/// (35 + 200) mod 36 = 19 and the bet wins 36 times: 1000 - 10 + 360. The estimate `Round(10400 / 1000.0)` = 10 s (rtl_emu, as
/// in the domain test) is taken off `play_time_origin`, and `WaitSeconds(1)` adds 1: 100 - 10 + 1. Then Esc leaves.
#[test]
fn the_clock_moves_the_wrong_way() {
    let entries = vec![key(Key::Char('2')), key(Key::Char('3')), line("19"), line("10"), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(1000), false, entries, &spins(&[0]));
    let mut want = board(int(1000));
    want.extend([View::RouletteNumberPrompt, View::BetPrompt]);
    want.extend(ball_steps(35, 200));
    want.push(balance(int(1350)));
    want.extend(round(int(1350)));
    want.extend([balance(int(1350)), leaving()]);
    assert_eq!(r.views, want);
    assert_eq!((r.visit, r.money, r.play_time_origin), (Visit { tries_left: 15 }, int(1350), 91));
}

/// KOM-180 case 5 (C12): each step ticks `Sound(100)` only when `sound_on` (0DB6:3D3E-3D49); `Delay(2)`, `NoSound` (0DB6:3D57)
/// and `Delay(k div 2)` always. Then `Sound(2000)` for `WaitSeconds(1)` and `NoSound`, with the sound off too (0DB6:3DE1-3DF1).
/// The croupier's click ends it. A colour bet on red (`1`, then `0`) loses on 19, which is black (set 0DB6:346C): 1000 - 10.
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

/// C11 with the R36 addendum: at the answer prompts the digits are answers, read raw: `2`, `3` and F1 are ignored there, `1` is
/// black («Черный») and odd («Нечет»), `0` red and even. A bet kind is read through `command_key`: `0` (F10) and `4` are
/// ignored. Each round here bets 0, which spins nothing and draws nothing; the rounds go on (no `leave`). Esc at an answer
/// leaves.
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
    assert_eq!(r.visit, Visit { tries_left: 13 });
}

/// C12: the ball goes on from where it stopped. Two spins of 200 steps each: 35 to 19, then 19 to 3 (219 mod 36). An even bet
/// (`2`, `0`) on 3 loses, an odd one (`2`, `1`) on 19 wins 2.0: 1000 - 10 + 20 - 10.
#[test]
fn the_ball_goes_on_from_where_it_stopped() {
    let entries = vec![key(Key::Char('2')), key(Key::Char('2')), key(Key::Char('1')), line("10"), key(Key::Char('2')), key(Key::Char('0')), line("10"), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(1000), false, entries, &spins(&[0, 0]));
    let cells: Vec<&View> = r.views.iter().filter(|v| matches!(v, View::RouletteCell(_))).collect();
    let want = [ball_steps(35, 200), ball_steps(19, 200)].concat();
    assert_eq!(cells, want.iter().collect::<Vec<_>>());
    assert_eq!(r.money, int(1000));
}

/// C11 through `read_int_in_range(0, 35)` (`ReadIntInRange` 0DB6:00E9 at 0DB6:3CAD): 36, -1 and `x` are refused with a `Beep`
/// and `LineAgain`; 0 passes. No Esc way out of the number.
#[test]
fn a_refused_number_beeps_and_is_read_again() {
    let entries = vec![key(Key::Char('2')), key(Key::Char('3')), line("36"), line("-1"), line("x"), line("0"), line("0"), key(Key::Esc), key(Key::Char('1'))];
    let r = slot(int(1000), true, entries, &spins(&[]));
    let mut want = board(int(1000));
    want.extend([View::RouletteNumberPrompt, View::LineAgain, View::LineAgain, View::LineAgain, View::BetPrompt, balance(int(1000))]);
    want.extend(round(int(1000)));
    want.extend([balance(int(1000)), leaving()]);
    assert_eq!(r.views, want);
    assert_eq!(r.cues, [SoundCue::Beep; 3]);
}

/// C4 in the roulette: with zero cash the round's first balance shows the secretary's box and sets `leave`, but the bet kind is
/// still read (0DB6:3B28); `AskBet` is skipped (0DB6:3CC1) and the box shows again at the round's end before the croupier.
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

/// C3 in the roulette: with no tries left `AskBet` shows the bouncer and the casino is left at once, with no balance and no
/// croupier (0DB6:3CCE). Roll 0 gives 11 tries, eleven bets of 0.
#[test]
fn with_no_tries_left_the_bouncer_ends_the_roulette() {
    let mut entries = vec![key(Key::Char('2'))];
    for _ in 0..11 {
        entries.extend([key(Key::Char('3')), line("1"), line("0")]);
    }
    entries.extend([key(Key::Char('3')), line("1"), key(Key::Enter)]);
    let r = slot(int(1000), false, entries, &[roll10(0)]);
    assert_eq!(r.visit, Visit { tries_left: 0 });
    let n = r.views.len();
    assert_eq!(r.views[n - 3..], [View::RouletteAsk, View::RouletteNumberPrompt, box_of("str_0db6_2d55", "str_0db6_2d5e")]);
    assert!(!r.views.contains(&leaving()));
}
