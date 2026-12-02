//! KOM-172 (R): the racetrack's field and the chosen horse (`spec/races.md` RC1, RC2) drawn into the 80 × 25 buffer.
//! KOM-177 (R): a race frame (RC3 to RC8). `DrawWindow(3, 5, 77, 21)` puts the frame one row down, on rows 6 to 22, and leaves `Window(4, 7, 76, 21)`.
use adapter_terminal::draw::Canvas;
use adapter_terminal::terminal::edit_line;
use app::ports::{CrtLine, Key, MessageError, MessageId, Messages, Param, RaceLane, View};

/// The Ukrainian rows of the ids the racetrack shows; R28: like `MessagesUk`, any other id is `UnknownId`.
struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
        let t = match id.0 {
            "str_0db6_20ce" => "Іподром",
            "str_0db6_20d7" => " ставка 1:",
            "str_0db6_20e3" => "______________________________________________",
            "str_0db6_2112" => "Ви ставите на : ",
            "str_0db6_2163" => "коня на кличку ",
            "ds_027e" => "Біла мітка",
            "ds_028a" => "Наполеон",
            "ds_0296" => "Костолом",
            "ds_02a2" => "Роккер",
            "ds_02ae" => "Ластівка",
            "ds_02ba" => "Пеггі",
            "ds_02c6" => "Блискавка",
            "ds_02d2" => "Бандера",
            "ds_02de" => "Перебудова",
            "ds_02ea" => "Ангіна",
            "ds_02f6" => "Піранья",
            "ds_0302" => "Гаврило",
            "str_0db6_2175" => "  Скільки:",
            "str_0db6_21b0" => "+++++++++++++++++++++++++++++++++++++++++++++++++",
            "str_0db6_21e2" => "  \u{b}",
            "str_0db6_21e6" => "Коло ",
            "str_0db6_21ec" => "На наступне коло вийшов кінь ",
            "str_0db6_220c" => "Кінь ",
            "str_0db6_2214" => "Переміг кінь на кличку ",
            "ds_0322" => " скинув вершника",
            _ => return Err(MessageError::UnknownId(id)),
        };
        Ok(t.into())
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Rows: the racetrack shows no parameter, got {p:?}")
    }
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

fn field() -> Canvas {
    field_of(["ds_02ae", "ds_02de", "ds_027e", "ds_02c6"])
}

fn field_of(horses: [&'static str; 4]) -> Canvas {
    field_with(&Rows, horses)
}

fn field_with(m: &dyn Messages, horses: [&'static str; 4]) -> Canvas {
    let lanes = horses.into_iter().zip(["3.6", "4.5", "5.3", "6.2"]);
    let lanes = lanes.map(|(id, odds)| RaceLane { horse: MessageId(id), odds: odds.into() }).collect();
    let mut c = Canvas::default();
    c.show(&View::Racetrack { lanes }, m).unwrap();
    c
}

/// The inside of the window from column 4 (the window's column 1) on screen row `r`, its trailing blanks dropped.
fn inside(c: &Canvas, r: u8) -> String {
    c.screen.row_text(r).chars().skip(3).take(73).collect::<String>().trim_end().into()
}

/// The frame on rows 6 to 22, columns 3 to 77, the title at 3 + (74 - 9) div 2 = 35; each lane `lane. `, the name left-aligned with
/// dots to 11 columns (the longest Ukrainian names, «Біла мітка» and «Перебудова», are 10; R43 item 1), « ставка 1:» and the odds;
/// the rule; the prompt.
#[test]
fn the_field_is_drawn_in_the_racetrack_window() {
    let c = field();
    let frame = |r: u8| c.screen.row_text(r).chars().skip(2).take(75).collect::<String>();
    assert_eq!(frame(6), format!("┌{}{}{}┐", "─".repeat(31), " Іподром ", "─".repeat(33)));
    assert_eq!(frame(22), format!("└{}┘", "─".repeat(73)));
    let rows: Vec<String> = (7..=12).map(|r| inside(&c, r)).collect();
    assert_eq!(
        rows,
        [
            "1. Ластівка... ставка 1:3.6",
            "2. Перебудова. ставка 1:4.5",
            "3. Біла мітка. ставка 1:5.3",
            "4. Блискавка.. ставка 1:6.2",
            "______________________________________________",
            "Ви ставите на :",
        ]
    );
    assert_eq!(c.screen.cursor(), (20, 12));
}

/// R43 item 1: with the shortest name («Пеггі», 5) and both longest («Біла мітка», «Перебудова», 10), « ставка» starts in one
/// column on every lane, 3 + 11 = 14 characters into the window (screen column 18), with a dot straight before it.
#[test]
fn the_bet_starts_in_one_column_after_a_dot_leader() {
    let c = field_of(["ds_02ba", "ds_027e", "ds_02de", "ds_02ea"]);
    assert_bet_at(&c, 14);
    assert_eq!(inside(&c, 7), "1. Пеггі...... ставка 1:3.6");
}

/// « ставка» starts `at` characters into the window on every lane, with a dot straight before it.
fn assert_bet_at(c: &Canvas, at: usize) {
    for r in 7..=10 {
        let row: Vec<char> = inside(c, r).chars().collect();
        let found = row.windows(7).position(|w| w.iter().collect::<String>() == " ставка");
        assert_eq!(found, Some(at), "row {r}: {}", inside(c, r));
        assert_eq!(row[at - 1], '.', "row {r}: {}", inside(c, r));
    }
}

/// The column comes from the longest name in the catalogue, not from the lanes drawn: four short names (longest «Гаврило», 7)
/// keep « ставка» at 14, and a catalogue whose undrawn «Гаврило» row is 15 characters moves it to 3 + 16 = 19.
#[test]
fn the_column_comes_from_the_longest_catalogue_name() {
    assert_bet_at(&field_of(["ds_02ba", "ds_02a2", "ds_02ea", "ds_0302"]), 14);
    struct Longer;
    impl Messages for Longer {
        fn text(&self, id: MessageId, p: &[Param]) -> Result<String, MessageError> {
            if id.0 == "ds_0302" { Ok("Дуже довге ім'я".into()) } else { Rows.text(id, p) }
        }
        fn param(&self, p: &Param) -> Result<String, MessageError> {
            Rows.param(p)
        }
    }
    assert_bet_at(&field_with(&Longer, ["ds_02ba", "ds_02a2", "ds_02ea", "ds_027e"]), 19);
}

/// `TextColor(3)` for the lanes and the rule (0DB6:22A3), `TextColor(0)` for the prompt (0DB6:2452), on the frame's background.
#[test]
fn the_lanes_are_in_cyan_and_the_prompt_in_black() {
    let c = field();
    let bg = c.screen.frame_bg;
    for (x, y) in [(4, 7), (29, 10), (4, 11)] {
        assert_eq!((c.screen.cell(x, y).fg, c.screen.cell(x, y).bg), (3, bg), "({x}, {y})");
    }
    assert_eq!((c.screen.cell(4, 12).fg, c.screen.cell(4, 12).bg), (0, bg));
}

/// RC2: «коня на кличку » after the prompt in colour 0, the name in colour 4 (0DB6:24BC), then `TextColor(0)` again (0DB6:24FF).
#[test]
fn the_chosen_horse_follows_the_prompt_in_red() {
    let mut c = field();
    c.show(&View::RaceChoice { horse: MessageId("ds_02ae") }, &Rows).unwrap();
    assert_eq!(inside(&c, 12), "Ви ставите на : коня на кличку Ластівка");
    assert_eq!(c.screen.cell(20, 12).fg, 0);
    assert_eq!(c.screen.cell(35, 12).fg, 4);
    assert_eq!(c.screen.fg, 0);
}

/// KOM-177 case 7 (R): a race frame. After the choice, the bet prompt at window (45, 6) and the typed «100» (its Enter moves to
/// the next row), the track line of «+» on window row 7; the markers «  ♂» (0Bh, CP866's picture) at `WriteAt(col, lane + 8)`,
/// each in colour `lane + 1`; lane 1's lap clears its own row and row 14, then «Коло 2» at (1, 14) and «На наступне коло вийшов
/// кінь Ластівка» at (9, 14); lane 2's mishap at (9, 15). Window row `r` is screen row `r + 6`, window column `c` screen `c + 3`.
#[test]
fn a_race_frame_is_drawn_in_the_racetrack_window() {
    let mut c = race_frame();
    assert_eq!(inside(&c, 12), format!("Ви ставите на : коня на кличку Ластівка{}  Скільки:100", " ".repeat(5)));
    assert_eq!(inside(&c, 13), "+".repeat(49));
    let rows: Vec<String> = (15..=21).map(|r| inside(&c, r)).collect();
    assert_eq!(
        rows,
        [
            "".to_string(),
            format!("{}♂", " ".repeat(4)),
            format!("{}♂", " ".repeat(2)),
            format!("{}♂", " ".repeat(3)),
            String::new(),
            "Коло 2  На наступне коло вийшов кінь Ластівка".into(),
            "        Кінь Перебудова скинув вершника".into(),
        ]
    );
    for (lane, col) in [(2u8, 5u8), (3, 3), (4, 4)] {
        assert_eq!(c.screen.cell(col + 3, lane + 14).fg, lane + 1, "lane {lane}");
    }
    c.show(&View::RaceWinner { horse: MessageId("ds_02ae") }, &Rows).unwrap();
    assert_eq!(inside(&c, 20), "Переміг кінь на кличку Ластівка");
    assert_eq!(inside(&c, 21), "        Кінь Перебудова скинув вершника");
}

fn race_frame() -> Canvas {
    let mut c = field();
    let views = [View::RaceChoice { horse: MessageId("ds_02ae") }, View::RaceBetPrompt];
    views.iter().for_each(|v| c.show(v, &Rows).unwrap());
    c.start_entry();
    let mut line = CrtLine::default();
    for key in [Key::Char('1'), Key::Char('0'), Key::Char('0'), Key::Enter] {
        edit_line(&mut line, key, 126, &mut c.screen);
    }
    let views = [
        View::RaceTrack,
        View::RaceMarker { lane: 1, col: 60 },
        View::RaceMarker { lane: 2, col: 3 },
        View::RaceMarker { lane: 3, col: 1 },
        View::RaceMarker { lane: 4, col: 2 },
        View::RaceMarker { lane: 1, col: 67 },
        View::RaceLap { lane: 1, lap: 2 },
        View::RaceNextLap { horse: MessageId("ds_02ae") },
        View::RaceMishap { horse: MessageId("ds_02de"), mishap: MessageId("ds_0322") },
    ];
    views.iter().for_each(|v| c.show(v, &Rows).unwrap());
    c
}
