//! UC4 use case (`spec/bankruptcy.md` rules 2 to 13, `turn-calendar.md` rule 13) with the port fakes (KOM-104 test cases
//! 4 and 6, and the boxes of case 5).
mod support;
use app::bankruptcy::{bankruptcy, poor_player_tip, Debtor, Outcome, Ports};
use app::main_screen::HighScores;
use domain::high_scores::{ScoreRow, ScoreTable};
use app::ports::*;
use domain::bankruptcy::LENT_SLOTS;
use domain::calendar::{Date, Turns};
use domain::market::Market;
use domain::money::format_money;
use domain::real48::Real48;
use domain::start::{Player, MAX_PLAYERS};
use support::*;

const NEG_9001_29: [u8; 6] = [0x8e, 0xc3, 0xf5, 0x28, 0xa5, 0x8c];
const RATIO_2: Draw = Draw::Random { n: 2, value: 0 };

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn t0() -> Timestamp {
    Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 }
}

struct World {
    players: [Player; MAX_PLAYERS],
    names: Vec<String>,
    market: Market,
    turns: Turns,
    date: Date,
    lent_total: Real48,
    lent_balance: [Real48; LENT_SLOTS],
    origin: i32,
    sound_on: bool,
    high_scores: HighScores,
    year_number: u8,
    presenter: FakePresenter,
    clock: FakeClock,
    speaker: FakeSpeaker,
}

impl World {
    /// Checklist S11: one player, money -9001.29, car 5 worth 46029; the car alone avoids the collapse.
    fn s11() -> Self {
        let mut players = [Player::default(); MAX_PLAYERS];
        players[0] = Player { money: Real48::from_bytes(NEG_9001_29), car: 5, house_rooms: 6, ..Player::default() };
        let turns = Turns { player_count: 1, current: 1, out: [false; MAX_PLAYERS], quit_flag: false, round_wrapped: false, money_snapshot: Real48::ZERO };
        World {
            players,
            names: vec!["a".into(), "b".into(), "c".into()],
            market: Market { car_value: int(46029), house_value: int(44711), land_price: int(230), oil_price: int(16), ..Market::default() },
            turns,
            date: Date { day_of_month: 9, month: 3, year: 2000 },
            lent_total: Real48::ZERO,
            lent_balance: [Real48::ZERO; LENT_SLOTS],
            origin: 43200,
            sound_on: false,
            high_scores: lit_table(),
            year_number: 1,
            presenter: FakePresenter::default(),
            clock: FakeClock::new(t0()),
            speaker: FakeSpeaker::default(),
        }
    }

    /// `count` players; player `current` owes 100000 and has nothing to sell but 1 acre: bankrupt after 4 lines.
    fn broke(count: u8, current: u8) -> Self {
        let mut w = Self::s11();
        w.turns.player_count = count;
        w.turns.current = current;
        w.market.car_value = Real48::ZERO;
        w.market.house_value = Real48::ZERO;
        w.players[usize::from(current) - 1] = Player { money: int(-100000), land: int(1), ..Player::default() };
        w
    }

    /// `keys` box keys (Enter), then `F(1)`, which `Bankruptcy` leaves unread: rule 6's key is the main loop's (`pass_day`).
    fn run(&mut self, keys: usize, draws: &[Draw]) -> Outcome {
        let mut script: Vec<Entry> = (0..keys).map(|_| Entry::Key(Key::Enter)).collect();
        script.push(Entry::Key(Key::F(1)));
        let mut input = FakeInput::new(script);
        let mut random = ScriptedRandom::new(draws);
        let d = Debtor {
            players: &mut self.players,
            names: &self.names,
            market: &mut self.market,
            turns: &mut self.turns,
            date: &mut self.date,
            lent_total: &mut self.lent_total,
            lent_balance: &mut self.lent_balance,
            play_time_origin: &mut self.origin,
            sound_on: self.sound_on,
            high_scores: &self.high_scores,
            year_number: self.year_number,
        };
        let mut ports = Ports { presenter: &mut self.presenter, input: &mut input, clock: &mut self.clock, random: &mut random, speaker: &mut self.speaker, log: &mut app::ports::NoLog };
        let out = bankruptcy(d, &mut ports).unwrap();
        assert_eq!(input.next_key(0), Some(Key::F(1)), "no key read after the last box");
        input.assert_done();
        random.finish();
        out
    }

    fn ids(&self) -> Vec<&str> {
        flat_ids(&self.presenter.views)
    }
}

/// Year 2000's table with two entries and rank 2 set: the year-end view of `year_number - 1 = 0` would light row 2.
fn lit_table() -> HighScores {
    let mut table = ScoreTable::empty();
    table.rows[0] = ScoreRow { name: "a".into(), score: 9, ..ScoreRow::placeholder() };
    table.rows[1] = ScoreRow { name: "b".into(), score: 8, ..ScoreRow::placeholder() };
    HighScores { table, rank: 2 }
}

const BANKRUPT_TO_LAND: [Draw; 2] = [RATIO_2, Draw::Random { n: 30, value: 0 }];
/// `MessageBox`'s `Delay(2)` after its click (0DB6:0AB2-0AC4).
const CLICK: u32 = 2;

/// Test case 5's box (rule 2): the first box carries the money with the unit, as checklist S11 shows it; then the
/// ratio box with `Str(ratio:1:2)`.
#[test]
fn first_boxes_carry_the_debt_and_the_ratio() {
    let mut w = World::s11();
    w.run(3, &[RATIO_2]);
    let b = boxes(&w.presenter.views);
    let owed = format_money(Real48::from_bytes(NEG_9001_29), true).unwrap();
    assert_eq!(owed.number(), "-  9001");
    assert_eq!(b[0], (Line::msg("str_0db6_45d2"), Line::with("str_0db6_45db", vec![Param::Money(owed)])));
    let ratio = Line::with("str_0db6_4616", vec![Param::Text("2.00".into())]).then(Line::msg("str_0db6_4641"));
    assert_eq!(b[1], (Line::msg("str_0db6_4601"), ratio));
}

/// Test case 4 (rule 13): each 2-second wait sleeps 2000 ms and adds 2 to the origin. Avoided after the car: one wait,
/// three keys (the two boxes and the avoided box), and the car line with car 5's name `ds_1739` and 23015.
#[test]
fn avoided_after_the_car_waits_once() {
    let mut w = World::s11();
    assert_eq!(w.run(3, &[RATIO_2]), Outcome::Avoided);
    assert_eq!((w.clock.slept.clone(), w.origin), (vec![CLICK, CLICK, 2000, CLICK], 43202));
    assert_eq!(flat_ids(&w.presenter.views[2..]), ["str_0db6_4658", "str_0db6_4671", "ds_1739", "str_0db6_4680", "str_0db6_455b", "str_0db6_4570"]);
    assert_eq!(params_of(&w.presenter.views, "str_0db6_4680"), [vec![Param::Money(format_money(int(23015), true).unwrap())]]);
}

/// Test case 4 and 6: the sale runs to land (four waits, +8), the player is bankrupt, and with one player the game ends
/// after the farewell box, the score table and the wipe (rule 11). No turn moves; the date is left alone.
#[test]
fn one_player_bankruptcy_ends_the_game() {
    let mut w = World::broke(1, 1);
    assert_eq!(w.run(4, &BANKRUPT_TO_LAND), Outcome::GameOver);
    assert_eq!((w.clock.slept.clone(), w.origin), (vec![CLICK, CLICK, 2000, 2000, 2000, 2000, CLICK, WIPE], 43208));
    assert_eq!(w.turns.out, [false; MAX_PLAYERS]);
    assert_eq!(w.date, Date { day_of_month: 9, month: 3, year: 2000 });
    let farewell = View::MessageBox { title: Line::msg("str_0db6_4757").then(Line::name("a")), text: Line::msg("str_0db6_4761") };
    let at = w.presenter.views.iter().position(|v| *v == farewell).unwrap();
    assert_eq!(at + 4, w.presenter.views.len(), "the farewell box, then the table's three views");
    assert!(!w.presenter.views.iter().any(|v| matches!(v, View::ToolkitAdvert | View::ToolkitAdvertMore)), "Halt(1): no advert (intro rule 17)");
    // rule 10: the remaining debt is printed as its absolute value: -100000 + 1 acre at 115 = 99885
    assert_eq!(params_of(&w.presenter.views, "str_0db6_4742"), [vec![Param::Money(format_money(int(99885), true).unwrap())]]);
    assert_eq!(w.speaker.tones(), [[Tone::Sound(1000), Tone::NoSound].repeat(3), vec![Tone::Sound(2000), Tone::NoSound]].concat(), "one click per box, no tune, the wipe");
}

/// `ScreenWipeOut`'s `Delay(3)` (0DB6:4540-4552).
const WIPE: u32 = 3;

/// Test case 6 and fault 4 (`high-scores.md` rule 21, 0DB6:5416-5436): after the farewell box a one-player bankruptcy shows
/// `ShowHighScores(year_number)`, titled a year ahead with no row lit although rank 2 is set, reads its key, then sounds the
/// wipe's `Sound(2000)`, `Delay(3)`, `NoSound` with sound off and on.
#[test]
fn a_one_player_bankruptcy_shows_the_table_a_year_ahead_then_the_wipe_tone() {
    for sound_on in [false, true] {
        let mut w = World::broke(1, 1);
        w.sound_on = sound_on;
        assert_eq!(w.run(4, &BANKRUPT_TO_LAND), Outcome::GameOver);
        let views = &w.presenter.views;
        let n = views.len();
        assert_eq!(views[n - 3], View::SaveScreen);
        let View::HighScores { year, highlight, .. } = &views[n - 2] else { panic!("{:?}", views[n - 2]) };
        assert_eq!((*year, *highlight), (2001, None), "sound_on {sound_on}");
        assert_eq!(views[n - 1], View::HighScoresClose);
        let tones = w.speaker.tones();
        assert_eq!(tones[tones.len() - 2..], [Tone::Sound(2000), Tone::NoSound], "sound_on {sound_on}");
        assert_eq!(w.clock.slept.last(), Some(&WIPE));
    }
}

/// Rule 10 (0DB6:52C8-53BF): the farewell tune only when `sound_on`, between the second box and the farewell box. Each
/// `PlayNote` holds its tone `units × 100` ms (0DB6:194F), then the `Delay` after it: 7000 + 1750 = 8750 ms in all. The
/// pitches are E1, G1 and F♯1 of equal temperament from C1 = 32.7032 Hz: 41.20, 49.00 and 46.25 Hz, rounded.
#[test]
fn farewell_tune_needs_sound_on() {
    let mut w = World::broke(1, 1);
    w.sound_on = true;
    w.run(4, &BANKRUPT_TO_LAND);
    let click = [Tone::Sound(1000), Tone::NoSound];
    let notes = [41, 41, 41, 41, 49, 46, 46, 41, 41, 41, 41].map(|hz| [Tone::Sound(hz), Tone::NoSound]).concat();
    let before_the_table = [&click[..], &click, &notes, &click].concat();
    assert_eq!(w.speaker.tones()[..before_the_table.len()], before_the_table);
    let tune: u32 = w.clock.slept[6..28].iter().sum();
    assert_eq!((tune, w.clock.slept[28]), (8750, CLICK), "11 notes and 11 pauses after the four 2-second waits, then the click");
}

/// Test case 6 with two players (rule 12): player 1 leaves, the turn box names player 2, the date is 1 January and the
/// year stays (2 is above 1).
#[test]
fn with_two_players_the_turn_moves_on() {
    let mut w = World::broke(2, 1);
    assert_eq!(w.run(4, &BANKRUPT_TO_LAND), Outcome::PlayerOut);
    assert_eq!((w.turns.out[0], w.turns.current), (true, 2));
    assert_eq!(w.date, Date { day_of_month: 1, month: 1, year: 2000 });
    let last = w.presenter.views.last().unwrap();
    // the name first, then «, теперь Ваша очередь» (0DB6:1543-157A)
    assert_eq!(*last, View::MessageBox { title: Line::msg("str_0db6_1469"), text: Line::named("b", "str_0db6_1475") });
}

/// Rule 12: when the turn wraps to a lower index the year goes up.
#[test]
fn a_wrap_adds_a_year() {
    let mut w = World::broke(2, 2);
    assert_eq!(w.run(4, &BANKRUPT_TO_LAND), Outcome::PlayerOut);
    assert_eq!((w.turns.out[1], w.turns.current), (true, 1));
    assert_eq!(w.date, Date { day_of_month: 1, month: 1, year: 2001 });
}

/// Rule 18.1: the last player in leaves; `NextPlayer` shows «Увы, Вы обанкротились, прощайте!» and the game ends.
#[test]
fn last_player_out_ends_the_game() {
    let mut w = World::broke(2, 2);
    w.turns.out[0] = true;
    assert_eq!(w.run(4, &BANKRUPT_TO_LAND), Outcome::GameOver);
    let ids = w.ids();
    assert_eq!(&ids[ids.len() - 2..], ["str_0db6_143d", "str_0db6_1448"]);
}

/// Test case 6 (turn-calendar rule 18.1, 0DB6:14E8-14FA): after the all-out box, the wipe's `Sound(2000)`, `Delay(3)`,
/// `NoSound` with sound off and on, and no score table.
#[test]
fn the_all_out_end_sounds_the_wipe_tone() {
    for sound_on in [false, true] {
        let mut w = World::broke(2, 2);
        w.turns.out[0] = true;
        w.sound_on = sound_on;
        assert_eq!(w.run(4, &BANKRUPT_TO_LAND), Outcome::GameOver);
        let tones = w.speaker.tones();
        assert_eq!(tones[tones.len() - 4..], [Tone::Sound(1000), Tone::NoSound, Tone::Sound(2000), Tone::NoSound], "sound_on {sound_on}");
        assert_eq!(w.clock.slept[w.clock.slept.len() - 2..], [CLICK, WIPE]);
        assert!(!w.presenter.views.iter().any(|v| matches!(v, View::HighScores { .. })));
        assert!(!w.presenter.views.iter().any(|v| matches!(v, View::ToolkitAdvert | View::ToolkitAdvertMore)), "Halt(1): no advert (intro rule 17)");
    }
}

/// Turn-calendar rule 6's key after a bankruptcy is the main loop's (KOM-171 Q2): `Bankruptcy` itself returns after its box keys,
/// so a call inside the daily events (`restaurant.md` R7) reads none. The main loop's read is tested in `main_screen.rs`.
#[test]
fn bankruptcy_reads_only_its_box_keys() {
    let mut w = World::s11();
    let mut input = FakeInput::new((0..3).map(|_| Entry::Key(Key::Enter)).collect());
    let mut random = ScriptedRandom::new(&[RATIO_2]);
    let d = Debtor {
        players: &mut w.players,
        names: &w.names,
        market: &mut w.market,
        turns: &mut w.turns,
        date: &mut w.date,
        lent_total: &mut w.lent_total,
        lent_balance: &mut w.lent_balance,
        play_time_origin: &mut w.origin,
        sound_on: false,
        high_scores: &w.high_scores,
        year_number: w.year_number,
    };
    let mut ports = Ports { presenter: &mut w.presenter, input: &mut input, clock: &mut w.clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    assert_eq!(bankruptcy(d, &mut ports).unwrap(), Outcome::Avoided);
    input.assert_done();
}

/// Turn-calendar rule 13: «Дорогой <name>!» / «На эти деньги Вы сможете » + the wish, one key.
#[test]
fn poor_player_tip_shows_the_wish() {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(vec![Entry::Key(Key::Enter)]);
    let mut clock = FakeClock::new(t0());
    let mut random = ScriptedRandom::new(&[]);
    let mut ports = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    poor_player_tip(2, "a", &mut ports);
    input.assert_done();
    // 'Дорогой ' + name + '!', 'На эти деньги Вы сможете ' + the wish (0000:0120-0178)
    let title = Line::msg("str_0000_00ec").then(Line::name("a")).then(Line::msg("str_0000_00f5"));
    let text = Line::msg("str_0000_00f7").then(Line::of(MessageId("ds_0082"), vec![]));
    assert_eq!(presenter.views, [View::MessageBox { title, text }]);
}

/// KOM-131 F2: `MessageBox` drops the keys typed before it draws (0DB6:0940-0950). A key pressed during the car line's
/// `WaitSeconds(2)` is pending when «Вам удалось избежать краха» opens; the box drops it and waits for the next key; `F1` is
/// left for the main loop.
#[test]
fn a_box_drops_a_key_typed_before_it_opens() {
    let mut w = World::s11();
    let script = vec![Entry::Key(Key::Enter), Entry::Key(Key::Enter), Entry::Pending(Key::Char('x')), Entry::Key(Key::Enter), Entry::Key(Key::F(1))];
    let mut input = FakeInput::new(script);
    let mut random = ScriptedRandom::new(&[RATIO_2]);
    let d = Debtor {
        players: &mut w.players,
        names: &w.names,
        market: &mut w.market,
        turns: &mut w.turns,
        date: &mut w.date,
        lent_total: &mut w.lent_total,
        lent_balance: &mut w.lent_balance,
        play_time_origin: &mut w.origin,
        sound_on: false,
        high_scores: &w.high_scores,
        year_number: w.year_number,
    };
    let mut ports = Ports { presenter: &mut w.presenter, input: &mut input, clock: &mut w.clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    assert_eq!(bankruptcy(d, &mut ports).unwrap(), Outcome::Avoided);
    assert_eq!(input.next_key(0), Some(Key::F(1)));
    input.assert_done();
    assert_eq!(input.flushes, 3, "one flush per box");
}

/// The order of what a box does, as one log: the presenter's views and cues and the input's reads.
#[derive(Default)]
struct Log(std::rc::Rc<std::cell::RefCell<Vec<String>>>);
struct LoggedPresenter(std::rc::Rc<std::cell::RefCell<Vec<String>>>);
impl Presenter for LoggedPresenter {
    fn show(&mut self, view: View) {
        self.0.borrow_mut().push(format!("show {:?}", view.ids()[0].0));
    }
    fn cue(&mut self, cue: SoundCue) {
        self.0.borrow_mut().push(format!("cue {cue:?}"));
    }
}
struct LoggedSpeaker(std::rc::Rc<std::cell::RefCell<Vec<String>>>);
impl Speaker for LoggedSpeaker {
    fn sound(&mut self, hz: u16) {
        self.0.borrow_mut().push(format!("sound {hz}"));
    }
    fn no_sound(&mut self) {
        self.0.borrow_mut().push("no sound".into());
    }
}
/// `FakeInput`, logging each call; every check is `FakeInput`'s.
struct LoggedInput(FakeInput, std::rc::Rc<std::cell::RefCell<Vec<String>>>);
impl PlayerInput for LoggedInput {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        let k = self.0.next_key(wait_ms);
        self.1.borrow_mut().push(format!("key {k:?}"));
        k
    }
    fn read_line(&mut self, max: usize) -> String {
        self.0.read_line(max)
    }
    fn flush(&mut self) {
        self.0.flush();
        self.1.borrow_mut().push("flush".into());
    }
    fn key_pressed(&mut self) -> bool {
        self.0.key_pressed()
    }
    fn input_line(&mut self) -> &mut CrtLine {
        self.0.input_line()
    }
}

/// KOM-131 F2: the box flushes, draws, takes its key, then clicks with `Delay(2)` whatever `sound_on` is (0DB6:0AB2-0AC4).
#[test]
fn a_box_flushes_then_draws_then_reads_then_clicks() {
    let log = Log::default();
    let mut presenter = LoggedPresenter(log.0.clone());
    let mut input = LoggedInput(FakeInput::new(vec![Entry::Key(Key::Enter)]), log.0.clone());
    let mut clock = FakeClock::new(t0());
    let mut random = ScriptedRandom::new(&[]);
    let mut speaker = LoggedSpeaker(log.0.clone());
    poor_player_tip(1, "a", &mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog });
    input.0.assert_done();
    assert_eq!(*log.0.borrow(), ["flush", "show \"str_0000_00ec\"", "key Some(Enter)", "sound 1000", "no sound"]);
    assert_eq!(clock.slept, [2]);
}

/// KOM-257 (rules 3 and 4, 0DB6:4853-488E): the sale starts after the ratio's box, so while it waits the car and the money are
/// as they were; the ratio is the only draw before it.
#[test]
fn the_sale_starts_after_the_ratio_box() {
    let mut w = World::s11();
    let ratio = Line::with("str_0db6_4616", vec![Param::Text("2.00".into())]).then(Line::msg("str_0db6_4641"));
    stop_at_box(&[RATIO_2], View::MessageBox { title: Line::msg("str_0db6_4601"), text: ratio }, |presenter, random| {
        let mut input = FakeInput::new(vec![Entry::Key(Key::Enter)]);
        let d = Debtor {
            players: &mut w.players,
            names: &w.names,
            market: &mut w.market,
            turns: &mut w.turns,
            date: &mut w.date,
            lent_total: &mut w.lent_total,
            lent_balance: &mut w.lent_balance,
            play_time_origin: &mut w.origin,
            sound_on: false,
            high_scores: &w.high_scores,
            year_number: 1,
        };
        let mut ports = Ports { presenter, input: &mut input, clock: &mut w.clock, random, speaker: &mut w.speaker, log: &mut app::ports::NoLog };
        let _ = bankruptcy(d, &mut ports);
    });
    assert_eq!((w.players[0].money, w.market.car_value), (Real48::from_bytes(NEG_9001_29), int(46029)));
}
