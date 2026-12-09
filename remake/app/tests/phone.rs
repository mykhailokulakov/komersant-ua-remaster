mod support;
use app::bankruptcy::Ports;
use app::daily_events::{daily_events, Stop};
use app::main_screen::GameState;
use app::phone::phone_call_check;
use app::ports::*;
use core::ops::ControlFlow;
use domain::bank::Accounts;
use domain::calendar::{Calendar, Date, Turns};
use domain::events::EventState;
use domain::market::Market;
use domain::money::format_money;
use domain::real48::Real48;
use domain::start::{Player, PriceHistory, Rates, StartState, MAX_PLAYERS};
use support::*;

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}
fn bytes(hex: &str) -> Real48 {
    let mut b = [0u8; 6];
    for (i, byte) in b.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    Real48::from_bytes(b)
}
fn real(seed: u32) -> Draw {
    Draw::Real(random_real_of(seed))
}
fn never() -> Draw {
    real(0xFFFF_FFFF)
}
fn roll(n: u16, k: u16) -> Draw {
    Draw::Random { n, value: k - 1 }
}
fn money(x: Real48, unit: bool) -> Param {
    Param::Money(format_money(x, unit).unwrap())
}
fn message_box(title: Line, text: Line) -> View {
    View::MessageBox { title, text }
}
fn row(id: &'static str) -> Line {
    Line::of(MessageId(id), vec![])
}

fn game(sound_on: bool) -> GameState {
    let zero = Real48::ZERO;
    let mut players = [Player::default(); MAX_PLAYERS];
    players[0] = Player { money: int(10_300), land: int(60), rating: int(6), car: 5, house_rooms: 3, ..Player::default() };
    let start = StartState {
        player_count: 1,
        players,
        rates: Rates { house_fee: zero, land_fee: zero, income_tax: zero, credit_percent: 9, lent_percent: 7, car_insurance_percent: 60, house_insurance_percent: 70 },
        market: Market { land_price: int(600), car_value: int(4000), house_value: int(2000), ..Market::default() },
        history: PriceHistory { land: [zero; 12], oil: [zero; 12] },
        oil_usage: zero,
        game_speed_divisor: 2,
    };
    let mut calendar = Calendar::at_start();
    calendar.date = Date { day_of_month: 10, month: 3, year: 2000 };
    GameState { start, turns: Turns::at_start(1), calendar, accounts: [Accounts::default(); MAX_PLAYERS], names: vec!["a".into()], score: 0, sound_on, borrow_count: 0, events: EventState::default(), music: None, high_scores: Default::default(), exchange: Default::default() }
}

const NUMBER: [u8; 7] = [3, 1, 4, 1, 5, 9, 2];
fn call() -> Vec<Draw> {
    [vec![real(1), roll(18, 17)], NUMBER.iter().map(|&d| roll(10, u16::from(d) + 1)).collect(), vec![roll(5, 2)]].concat()
}
fn digits() -> Vec<Entry> {
    NUMBER.iter().map(|&d| Entry::Key(Key::Char(char::from(b'0' + d)))).collect()
}
fn offer() -> Vec<Draw> {
    vec![roll(7, 1), roll(10, 4), Draw::Random { n: 2, value: 0 }, real(0)]
}
fn price() -> Real48 {
    bytes("89ffffffff79")
}
fn acres() -> Real48 {
    bytes("82713d0ad703")
}

const START: Timestamp = Timestamp { year: 2000, month: 3, day: 10, hour: 12, minute: 0, second: 0, hundredths: 0 };
const T0: u32 = 12 * 3_600_000;

struct Run {
    views: Vec<View>,
    calls: Vec<(u32, Tone)>,
    end: ControlFlow<Stop>,
    input: FakeInput,
}

fn run_with(g: &mut GameState, draws: &[Draw], keys: Vec<Entry>, chain: bool) -> Run {
    let clock = ScriptedClock::new(START);
    let mut input = FakeInput::timed(keys, &clock);
    let mut presenter = FakePresenter::default();
    let mut random = ScriptedRandom::new(draws);
    let mut speaker = FakeSpeaker::timed(&clock);
    let mut c = clock.clone();
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut c, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog };
    let end = if chain { daily_events(g, &mut p) } else { phone_call_check(g, &mut p) }.unwrap();
    random.finish();
    Run { views: presenter.views, calls: speaker.calls.iter().map(|&(ms, t)| (ms - T0, t)).collect(), end, input }
}
fn run(g: &mut GameState, draws: &[Draw], keys: Vec<Entry>) -> Run {
    let r = run_with(g, draws, keys, false);
    r.input.assert_done();
    r
}

fn click(ms: u32) -> Vec<(u32, Tone)> {
    vec![(ms, Tone::Sound(1000)), (ms + 2, Tone::NoSound)]
}
fn enters(n: usize) -> Vec<Entry> {
    vec![Entry::Key(Key::Enter); n]
}

fn secretary() -> View {
    message_box(row("str_05d0_0bd1"), Line::msg("str_05d0_1607").then(row("ds_10a7")).then(row("ds_1194")).then(Line::msg("str_05d0_1613")))
}
fn phone() -> View {
    View::Phone { surname: MessageId("ds_1194"), number: NUMBER }
}
fn dialled(place: u8, digit: u8) -> [View; 3] {
    [View::PhoneTyped { place, key: char::from(b'0' + digit) }, View::PhoneKey { digit, lit: true }, View::PhoneKey { digit, lit: false }]
}

fn dial_and_rings(sound_on: bool, at: u32, rings: u32) -> Vec<(u32, Tone)> {
    let mut v = vec![];
    if sound_on {
        v.push((at, Tone::Sound(600)));
    }
    let mut t = at;
    for &d in &NUMBER {
        if sound_on {
            v.push((t, Tone::Sound((48 + u16::from(d)) * 50)));
        }
        t += 400;
        v.push((t, Tone::NoSound));
    }
    for _ in 0..rings {
        if sound_on {
            v.push((t, Tone::Sound(600)));
        }
        v.push((t + 1000, Tone::NoSound));
        t += 3000;
    }
    v
}

#[test]
fn the_call_dials_rings_and_finds_nobody_home_under_one_acre() {
    for sound_on in [true, false] {
        let mut g = game(sound_on);
        g.start.players[0].money = int(9);
        let r = run(&mut g, &[call(), offer()].concat(), [enters(1), digits(), enters(1)].concat());
        assert_eq!(r.end, ControlFlow::Break(Stop::Day));
        let mut views = vec![secretary(), phone()];
        (1..).zip(NUMBER).for_each(|(place, d)| views.extend(dialled(place, d)));
        views.push(message_box(row("str_05d0_0bd1"), Line::msg("str_05d0_16af")));
        assert_eq!(r.views, views);
        let end = 2 + 7 * 400 + 3 * 3000;
        assert_eq!(r.calls, [click(0), dial_and_rings(sound_on, 2, 3), click(end)].concat(), "sound_on {sound_on}");
        assert_eq!(g.calendar.play_time_origin, 9);
    }
}

#[test]
fn nine_rings_find_nobody_home() {
    let mut g = game(false);
    let draws = [call(), vec![roll(7, 7), roll(10, 4), Draw::Random { n: 2, value: 0 }, real(0)]].concat();
    let r = run(&mut g, &draws, [enters(1), digits(), enters(1)].concat());
    assert_eq!(r.views.last(), Some(&message_box(row("str_05d0_0bd1"), Line::msg("str_05d0_16af"))));
    assert_eq!(g.calendar.play_time_origin, 27);
    assert_eq!(r.calls.last().map(|c| c.0), Some(2 + 2800 + 27_000 + 2));
}

#[test]
fn seven_non_digit_keys_dial() {
    let sets = [
        [Key::Enter, Key::F(1), Key::Esc, Key::Char('a'), Key::Char('\u{200B}'), Key::Del, Key::Backspace],
        [Key::Other(0xC8), Key::Other(0xD2), Key::Other(0xCF), Key::Char('a'), Key::Other(0xC9), Key::Other(0x01), Key::Other(0x9E)],
    ];
    for (keys, sound_on) in sets.into_iter().flat_map(|s| [(s, true), (s, false)]) {
        let mut g = game(sound_on);
        g.start.players[0].money = int(9);
        let keys = keys.map(Entry::Key);
        let r = run(&mut g, &[call(), offer()].concat(), [enters(1), keys.to_vec(), enters(1)].concat());
        let typed = (1..).zip(['·', '·', '·', 'a', '·', '·', '·']).map(|(place, key)| View::PhoneTyped { place, key });
        let views = [vec![secretary(), phone()], typed.collect(), vec![message_box(row("str_05d0_0bd1"), Line::msg("str_05d0_16af"))]].concat();
        assert_eq!(r.views, views);
        let mut tones = click(0);
        if sound_on {
            tones.push((2, Tone::Sound(600)));
        }
        for k in 0..3 {
            if sound_on {
                tones.push((2 + k * 3000, Tone::Sound(600)));
            }
            tones.push((2 + k * 3000 + 1000, Tone::NoSound));
        }
        assert_eq!(r.calls, [tones, click(2 + 9000)].concat(), "sound_on {sound_on}");
    }
}

#[test]
fn a_wrong_digit_ends_the_call_and_leaves_the_key() {
    for (sound_on, waiting) in [(true, Key::F(2)), (false, Key::F(2)), (true, Key::Other(0xD1)), (false, Key::Other(0x01))] {
        let mut g = game(sound_on);
        let keys = [enters(1), vec![Entry::Key(Key::Char('3')), Entry::Key(Key::Char('1')), Entry::Key(Key::Char('7'))]].concat();
        let keys = [keys, vec![Entry::Timeout, Entry::Timeout, Entry::Pending(waiting)]].concat();
        let r = run_with(&mut g, &call(), keys, false);
        assert_eq!(r.end, ControlFlow::Break(Stop::Day));
        let views = [vec![secretary(), phone()], dialled(1, 3).to_vec(), dialled(2, 1).to_vec(), dialled(3, 7).to_vec(), vec![View::WrongNumber]].concat();
        assert_eq!(r.views, views);
        let mut tones = click(0);
        if sound_on {
            tones.push((2, Tone::Sound(600)));
        }
        let mut t = 2;
        for key in [b'3', b'1', b'7'] {
            if sound_on {
                tones.push((t, Tone::Sound(u16::from(key) * 50)));
            }
            t += 400;
            tones.push((t, Tone::NoSound));
        }
        for _ in 0..3 {
            if sound_on {
                tones.push((t, Tone::Sound(600)));
            }
            tones.push((t + 600, Tone::NoSound));
            t += 1000;
        }
        assert_eq!(r.calls, tones, "sound_on {sound_on}");
        let mut input = r.input;
        assert_eq!(input.next_key(NO_LIMIT), Some(waiting), "the key waits for the main loop");
        input.assert_done();
    }
}

#[test]
fn a_wrong_digit_ends_the_chain() {
    let mut g = game(false);
    let before = [vec![never(); 8], vec![roll(5, 1), never()], vec![never(); 4]].concat();
    let keys = [enters(1), vec![Entry::Key(Key::Char('0')), Entry::Pending(Key::Esc)]].concat();
    let r = run_with(&mut g, &[before, call()].concat(), keys, true);
    assert_eq!(r.end, ControlFlow::Break(Stop::Day));
    assert_eq!(r.views.last(), Some(&View::WrongNumber));
}

fn offer_boxes() -> Vec<View> {
    let caller = row("ds_1194");
    vec![
        message_box(caller.clone(), Line::with("str_05d0_16bf", vec![money(acres(), false)]).then(Line::with("str_05d0_16d5", vec![money(price(), true)]))),
        message_box(caller, Line::msg("str_05d0_16e5").then(row("ds_1990")).then(Line::msg("str_05d0_16f0"))),
    ]
}

#[test]
fn a_refused_offer_ends_the_call() {
    let mut g = game(false);
    let r = run(&mut g, &[call(), offer()].concat(), [enters(1), digits(), enters(1), vec![Entry::Key(Key::Char('Д'))]].concat());
    assert_eq!(r.end, ControlFlow::Break(Stop::Day));
    assert_eq!(r.views[r.views.len() - 2..], offer_boxes()[..]);
    assert_eq!(g.start.players[0].money, int(10_300));
}

fn ticket_box(fare: i32) -> View {
    message_box(row("str_05d0_0bd1"), Line::with("str_05d0_1717", vec![money(int(fare), true)]))
}
fn return_box(fare: i32) -> View {
    message_box(row("str_05d0_0bd1"), Line::with("str_05d0_1873", vec![money(int(fare), true)]))
}
fn accept() -> Vec<Entry> {
    [enters(1), digits(), enters(1), vec![Entry::Key(Key::Char('1'))]].concat()
}

#[test]
fn the_deal_charges_the_return_ticket_once() {
    for sound_on in [true, false] {
        let mut g = game(sound_on);
        let draws = [call(), offer(), vec![real(0), never(), never(), real(0)]].concat();
        let r = run(&mut g, &draws, [accept(), enters(3)].concat());
        assert_eq!(r.end, ControlFlow::Break(Stop::Day));
        let deal = message_box(row("ds_1194"), Line::msg("str_05d0_18da"));
        assert_eq!(r.views[r.views.len() - 5..], [offer_boxes(), vec![ticket_box(300), deal, return_box(300)]].concat()[..]);
        let pl = g.start.players[0];
        assert_eq!((pl.money, pl.land), (int(8670), bytes("86d7a3703d78")));
        let t = 2 + 2800 + 9000;
        let mut tones = [click(t), click(t + 2), click(t + 4)].concat();
        let mut s = t + 6;
        if sound_on {
            for i in 1..=100 {
                tones.push((s, Tone::Sound(40 * i)));
                s += 10;
            }
        }
        tones.push((s + 2000, Tone::NoSound));
        tones.extend([click(s + 2000), click(s + 2002)].concat());
        assert_eq!(r.calls[r.calls.len() - tones.len()..], tones[..], "sound_on {sound_on}");
        assert_eq!(g.calendar.play_time_origin, 9 + 2);
    }
}

#[test]
fn the_crash_news_and_the_doctor() {
    let mut g = game(false);
    let draws = [call(), offer(), vec![real(0), real(1), real(1), roll(5, 2), never(), real(0)]].concat();
    let r = run(&mut g, &draws, [accept(), enters(7)].concat());
    let news = [("str_05d0_172f", "str_05d0_1739"), ("str_05d0_176b", "str_05d0_1779"), ("str_05d0_1790", "str_05d0_179e"), ("str_05d0_1112", "str_05d0_17b6")];
    let boxes: Vec<View> = news.iter().map(|(a, b)| message_box(Line::msg(a), Line::msg(b))).collect();
    assert_eq!(r.views[r.views.len() - 6..r.views.len() - 2], boxes[..]);
    assert_eq!((g.calendar.hospital_days_left[0], g.calendar.play_time_origin), (7, 9 + 2 + 1));
}

fn hijack_boxes(back: i32) -> Vec<View> {
    vec![
        message_box(Line::msg("str_05d0_17ee"), Line::msg("str_05d0_17f9")),
        message_box(Line::msg("str_05d0_17ee"), Line::msg("str_05d0_1830").then(row("ds_1a43"))),
        message_box(row("ds_1194"), Line::msg("str_05d0_1845")),
        return_box(back),
    ]
}

#[test]
fn the_hijack_and_the_stolen_briefcase() {
    let mut g = game(false);
    let draws = [call(), offer(), vec![real(0), never(), real(1), roll(6, 6), real(0), real(1), real(0)]].concat();
    let r = run(&mut g, &draws, [accept(), enters(7)].concat());
    assert_eq!(r.end, ControlFlow::Break(Stop::Day));
    let stolen = [
        message_box(Line::msg("str_05d0_0d4f"), Line::msg("str_05d0_1893")),
        message_box(Line::msg("str_05d0_18c5"), Line::with("str_05d0_18c9", vec![money(int(6000), true)])),
    ];
    assert_eq!(r.views[r.views.len() - 6..], [hijack_boxes(600), stolen.to_vec()].concat()[..]);
    let pl = g.start.players[0];
    assert_eq!((pl.money, pl.land), (int(10_300 - 300 - 600 - 6000), int(60)));
}

#[test]
fn the_hijack_and_the_doctor() {
    let mut g = game(false);
    let draws = [call(), offer(), vec![real(0), never(), real(1), roll(6, 6), real(0), never(), real(1), roll(7, 7)]].concat();
    let r = run(&mut g, &draws, [accept(), enters(6)].concat());
    let doctor = message_box(Line::msg("str_05d0_1112"), Line::msg("str_05d0_17b6"));
    assert_eq!(r.views[r.views.len() - 5..], [hijack_boxes(600), vec![doctor]].concat()[..]);
    assert_eq!(g.calendar.hospital_days_left[0], 14);
}

#[test]
fn the_fake_polls_as_the_terminal_does() {
    let mut input = FakeInput::new(vec![Entry::Timeout, Entry::Pending(Key::Enter), Entry::Key(Key::Esc), Entry::Key(Key::Home)]);
    assert!(!input.key_pressed());
    assert!(input.key_pressed() && input.key_pressed());
    assert_eq!(input.next_key(NO_LIMIT), Some(Key::Enter));
    assert!(input.key_pressed(), "a typed key is waiting");
    input.flush();
    assert_eq!(input.next_key(NO_LIMIT), Some(Key::Home), "the flush dropped the polled key");
    input.assert_done();
}

#[test]
fn the_fake_refuses_a_poll_it_cannot_answer() {
    let cases = [(Entry::Line("a".into()), "a line"), (Entry::KeyAfter(5, Key::Enter), "a key during a wait")];
    for (entry, why) in cases {
        let e = std::panic::catch_unwind(move || FakeInput::new(vec![entry]).key_pressed()).unwrap_err();
        assert!(e.downcast_ref::<&str>().is_some_and(|m| m.contains(why)), "{why}");
    }
    let e = std::panic::catch_unwind(|| FakeInput::new(vec![]).key_pressed()).unwrap_err();
    assert!(e.downcast_ref::<String>().is_some_and(|m| m.contains("keys ran out")));
}

fn up_to_box(g: &mut GameState, draws: &[Draw], keys: Vec<Entry>, want: View) {
    stop_at_box(draws, want, |presenter, random| {
        let clock = ScriptedClock::new(START);
        let mut input = FakeInput::timed(keys, &clock);
        let mut speaker = FakeSpeaker::timed(&clock);
        let mut c = clock.clone();
        let mut p = Ports { presenter, input: &mut input, clock: &mut c, random, speaker: &mut speaker, log: &mut app::ports::NoLog };
        let _ = phone_call_check(g, &mut p);
    });
}

#[test]
fn the_doctor_and_the_briefcase_change_the_state_after_their_box() {
    let doctor = message_box(Line::msg("str_05d0_1112"), Line::msg("str_05d0_17b6"));
    let mut g = game(false);
    let draws = [call(), offer(), vec![real(0), real(1), real(1), roll(5, 2)]].concat();
    up_to_box(&mut g, &draws, [accept(), enters(4)].concat(), doctor.clone());
    assert_eq!(g.calendar.hospital_days_left[0], 0, "the crash");
    let mut g = game(false);
    let draws = [call(), offer(), vec![real(0), never(), real(1), roll(6, 6), real(0), never(), real(1), roll(7, 7)]].concat();
    up_to_box(&mut g, &draws, [accept(), enters(5)].concat(), doctor);
    assert_eq!(g.calendar.hospital_days_left[0], 0, "the hijack");
    let mut g = game(false);
    let draws = [call(), offer(), vec![real(0), never(), real(1), roll(6, 6), real(0), real(1)]].concat();
    up_to_box(&mut g, &draws, [accept(), enters(5)].concat(), message_box(Line::msg("str_05d0_0d4f"), Line::msg("str_05d0_1893")));
    assert_eq!(g.start.players[0].money, int(10_300 - 300 - 600), "the briefcase");
}
