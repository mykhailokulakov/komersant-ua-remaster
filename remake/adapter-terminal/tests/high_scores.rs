use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::ROWS;
use app::ports::{Line, MessageError, MessageId, Messages, Param, ScoreLine, View};
use domain::money::format_money;
use domain::real48::Real48;

fn row(id: MessageId) -> Option<&'static str> {
    Some(match id.0 {
        "str_0db6_3fb2" => "Best ",
        "str_0db6_3fc6" => " year",
        "str_0db6_3fcc" => "    NAME",
        "str_0db6_4015" => "_____",
        "str_0db6_177a" => "ДД-ММ-РР",
        "str_0db6_0b0b" => " mln",
        "rmk_score_vitalii" => "Віталій",
        _ => return None,
    })
}

struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
        row(id).map(String::from).ok_or(MessageError::UnknownId(id))
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Rows: no table view shows a bare parameter, got {p:?}")
    }
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("str_0db6_0b10");
    assert_eq!(Rows.text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
    let mut rows = vec![line("Ann", 2_000_000_000, "1-01-00", 150)];
    rows.extend((2..=15).map(|_| line("x", 0, "1-01-00", 0)));
    assert_eq!(Canvas::default().show(&View::HighScores { year: 2002, rows, highlight: None }, &Rows), Err(MessageError::UnknownId(unknown)));
}

fn line(name: &str, grobl: i32, date: &str, score: u16) -> ScoreLine {
    let m = |n| format_money(Real48::from_i32(n), false).unwrap();
    ScoreLine { name: Line::name(name), grobl: m(grobl), land: m(5), oil: m(7), time: "00:15:00".into(), date: date.into(), score }
}

fn table() -> View {
    let mut rows = vec![line("Віктор", 1000, "27-09-91", 202), line("Ann", 2_500_000, "1-01-00", 150)];
    rows.extend((3..=15).map(|_| line("**********", 0, "DD-MM-YY", 0)));
    View::HighScores { year: 2002, rows, highlight: Some(2) }
}

fn colours(c: &Canvas, row: u8, cols: std::ops::RangeInclusive<u8>) -> Vec<u8> {
    cols.map(|col| c.screen.cell(col, row).fg).collect()
}

#[test]
fn the_table_is_drawn_where_and_how_the_original_draws_it() {
    let mut c = Canvas::default();
    c.show(&table(), &Rows).unwrap();
    assert!(c.screen.row_text(3).contains(" Best 2002 year "), "title on the frame's top edge: {:?}", c.screen.row_text(3));
    let inside = |row: u8| c.screen.row_text(row).chars().skip(3).take(73).collect::<String>();
    assert_eq!(inside(4).trim_end(), "    NAME");
    assert_eq!(inside(5).trim_end(), "_____");
    let expected = format!("{:>10}{:>13}{:>13}{:>13}{:>9}{:>9}{:>6}", "Віктор", "1000", "5", "7", "00:15:00", "27-09-91", 202);
    assert_eq!(inside(6), expected);
    assert_eq!(inside(7), format!("{:>10}{:>13}{:>13}{:>13}{:>9}{:>9}{:>6}", "Ann", format!("{} mln", format_money(Real48::from_i32(2_500_000), false).unwrap().number()), "5", "7", "00:15:00", "1-01-00", 150));
    assert_eq!(inside(8), format!("{:>10}{:>13}{:>13}{:>13}{:>9}{:>9}{:>6}", "**********", "0", "5", "7", "00:15:00", "DD-MM-YY", 0));
    assert_eq!(colours(&c, 4, 4..=4), [15], "header");
    assert_eq!(colours(&c, 5, 4..=4), [14], "underline");
    assert_eq!(colours(&c, 6, 4..=76), [vec![3; 10], vec![2; 39], vec![14; 9], vec![7; 9], vec![15; 6]].concat());
    assert_eq!(colours(&c, 7, 4..=76), [vec![4; 67], vec![15; 6]].concat());
    assert_eq!(c.screen.row_text(21).chars().nth(3), Some(' '), "rows 6 to 20 hold the 15 lines");
}

#[test]
fn a_shipped_players_full_name_is_drawn_in_the_name_field() {
    let mut c = Canvas::default();
    let mut shipped = line("", 1000, "31-12-92", 198);
    shipped.name = Line::msg("rmk_score_vitalii");
    c.show(&View::HighScores { year: 2000, rows: vec![shipped, line("vit", 1000, "31-12-92", 198)], highlight: None }, &Rows).unwrap();
    let inside = |row: u8| c.screen.row_text(row).chars().skip(3).take(73).collect::<String>();
    let rest = format!("{:>13}{:>13}{:>13}{:>9}{:>9}{:>6}", "1000", "5", "7", "00:15:00", "31-12-92", 198);
    assert_eq!(inside(6), format!("   Віталій{rest}"));
    assert_eq!(inside(7), format!("       vit{rest}"));
}

#[test]
fn a_short_table_leaves_the_rest_of_the_window_blank() {
    let inside = |c: &Canvas, row: u8| c.screen.row_text(row).chars().skip(3).take(73).collect::<String>();
    let mut c = Canvas::default();
    let rows = vec![line("Віктор", 1000, "27-09-91", 202), line("Ann", 5, "1-01-00", 150)];
    c.show(&View::HighScores { year: 2002, rows, highlight: None }, &Rows).unwrap();
    assert!(c.screen.row_text(3).contains(" Best 2002 year "));
    assert_eq!(inside(&c, 7).trim_start().split_whitespace().next(), Some("Ann"));
    assert!((8..=20).all(|row| inside(&c, row).trim().is_empty()), "{:?}", (8..=20).map(|r| inside(&c, r)).collect::<Vec<_>>());
    let mut c = Canvas::default();
    c.show(&View::HighScores { year: 2002, rows: vec![], highlight: None }, &Rows).unwrap();
    assert_eq!(inside(&c, 4).trim_end(), "    NAME");
    assert!((6..=20).all(|row| inside(&c, row).trim().is_empty()));
}

#[test]
fn closing_the_table_puts_the_cells_back_and_keeps_the_window() {
    let mut c = Canvas::default();
    c.screen.write_at(1, 10, "under");
    let before: Vec<String> = (1..=ROWS).map(|r| c.screen.row_text(r)).collect();
    c.show(&View::SaveScreen, &Rows).unwrap();
    c.show(&table(), &Rows).unwrap();
    c.show(&View::HighScoresClose, &Rows).unwrap();
    assert_eq!((1..=ROWS).map(|r| c.screen.row_text(r)).collect::<Vec<_>>(), before);
    c.screen.goto(1, 1);
    assert_eq!(c.screen.cursor(), (4, 4), "the score window (4, 4, 77, 21) is still the current one (no Window call, 0DB6:43CF)");
}

#[test]
#[should_panic(expected = "Rows:")]
fn the_stub_refuses_a_bare_parameter() {
    let _ = Rows.param(&Param::Int(3));
}
