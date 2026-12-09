use adapter_terminal::draw::Canvas;
use adapter_terminal::terminal::edit_line;
use app::ports::{CrtLine, Key, MessageError, MessageId, Messages, Param, RaceLane, View};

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
            "ds_02a2" => "Рокер",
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

fn inside(c: &Canvas, r: u8) -> String {
    c.screen.row_text(r).chars().skip(3).take(73).collect::<String>().trim_end().into()
}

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

#[test]
fn the_bet_starts_in_one_column_after_a_dot_leader() {
    let c = field_of(["ds_02ba", "ds_027e", "ds_02de", "ds_02ea"]);
    assert_bet_at(&c, 14);
    assert_eq!(inside(&c, 7), "1. Пеггі...... ставка 1:3.6");
}

fn assert_bet_at(c: &Canvas, at: usize) {
    for r in 7..=10 {
        let row: Vec<char> = inside(c, r).chars().collect();
        let found = row.windows(7).position(|w| w.iter().collect::<String>() == " ставка");
        assert_eq!(found, Some(at), "row {r}: {}", inside(c, r));
        assert_eq!(row[at - 1], '.', "row {r}: {}", inside(c, r));
    }
}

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

#[test]
fn the_lanes_are_in_cyan_and_the_prompt_in_black() {
    let c = field();
    let bg = c.screen.frame_bg;
    for (x, y) in [(4, 7), (29, 10), (4, 11)] {
        assert_eq!((c.screen.cell(x, y).fg, c.screen.cell(x, y).bg), (3, bg), "({x}, {y})");
    }
    assert_eq!((c.screen.cell(4, 12).fg, c.screen.cell(4, 12).bg), (0, bg));
}

#[test]
fn the_chosen_horse_follows_the_prompt_in_red() {
    let mut c = field();
    c.show(&View::RaceChoice { horse: MessageId("ds_02ae") }, &Rows).unwrap();
    assert_eq!(inside(&c, 12), "Ви ставите на : коня на кличку Ластівка");
    assert_eq!(c.screen.cell(20, 12).fg, 0);
    assert_eq!(c.screen.cell(35, 12).fg, 4);
    assert_eq!(c.screen.fg, 0);
}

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
