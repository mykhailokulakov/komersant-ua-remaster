use adapter_messages::MessagesUk;
use adapter_terminal::draw::Canvas;
use app::ports::{Line, Messages, View};

#[test]
fn the_notice_sentence_is_on_one_row_and_the_rest_follow() {
    let m = MessagesUk::new().unwrap();
    let mut c = Canvas::default();
    for id in ["str_0ab6_1a6c", "str_0ab6_1a7a", "str_0ab6_1aa0", "str_0ab6_1abd", "str_0ab6_1af2", "str_0ab6_1b0c", "str_0ab6_1b1c"] {
        c.show(&View::Text(Line::msg(id)), &m).unwrap();
    }
    let inside = |row: u8| c.screen.row_text(row).chars().chain(std::iter::repeat(' ')).skip(10).take(59).collect::<String>();
    assert_eq!(inside(4), " КОМЕРСАНТ - некомерційна програма, вільна для поширення.  ");
    assert_eq!(inside(5).trim(), "Будемо вдячні Вам за Ваші пропозиції та зауваження");
    assert_eq!(inside(6).trim(), "");
    assert_eq!(inside(7).trim(), "<< Телефон для зв'язку >>");
    assert_eq!(inside(8).trim(), "(044) 443-01-54  Rada Ltd.  КИЇВ");
    assert_eq!(inside(9).trim(), "");
    assert_eq!((c.screen.cell(12, 4).fg, c.screen.cell(24, 4).fg), (12, 3));
}

const NOTICE: [&str; 7] = ["str_0ab6_1a6c", "str_0ab6_1a7a", "str_0ab6_1aa0", "str_0ab6_1abd", "str_0ab6_1af2", "str_0ab6_1b0c", "str_0ab6_1b1c"];
const CREDITS: [&str; 2] = ["rmk_credit_remaster", "rmk_credit_github"];

fn shown(ids: &[&'static str]) -> Canvas {
    let m = MessagesUk::new().unwrap();
    let mut c = Canvas::default();
    for id in ids {
        c.show(&View::Text(Line::msg(id)), &m).unwrap();
    }
    c
}

#[test]
fn the_remaster_credit_has_a_blank_row_before_and_after_it() {
    let c = shown(&[&NOTICE[..], &CREDITS[..]].concat());
    let original = shown(&NOTICE);
    for row in 3..=8u8 {
        assert_eq!(c.screen.row_text(row), original.screen.row_text(row), "row {row}");
    }
    let inside = |row: u8| c.screen.row_text(row).chars().chain(std::iter::repeat(' ')).skip(10).take(59).collect::<String>();
    assert_eq!(inside(9), " ".repeat(59));
    assert_eq!(inside(10), format!("{}Ремастер і переклад: Михайло Кулаков, 2026{}", " ".repeat(8), " ".repeat(9)));
    assert_eq!(inside(11), format!("{}github.com/mykhailokulakov{}", " ".repeat(16), " ".repeat(17)));
    assert_eq!(inside(12), format!(" ○{}○ ", " ".repeat(55)));
    for row in 3..=12u8 {
        for col in 11..=69u8 {
            assert_eq!(c.screen.cell(col, row).bg, 0, "({col}, {row})");
        }
    }
    assert_eq!((c.screen.cell(19, 10).fg, c.screen.cell(27, 11).fg), (3, 3));
    for row in 2..=24u8 {
        for col in 2..=79u8 {
            if !((3..=12).contains(&row) && (11..=69).contains(&col)) {
                assert_eq!(c.screen.cell(col, row).ch, '$', "({col}, {row})");
            }
        }
    }
}

#[test]
fn the_bureaucrat_window_opens_below_the_notice() {
    let before = shown(&[&NOTICE[..], &CREDITS[..]].concat());
    let c = shown(&[&NOTICE[..], &CREDITS[..], &["str_0ab6_1bc2", "str_0ab6_1bcb"][..]].concat());
    for row in 1..=12u8 {
        assert_eq!(c.screen.row_text(row), before.screen.row_text(row), "row {row}");
    }
    assert_eq!(c.screen.cell(15, 13).ch, '┌');
    assert_eq!(c.screen.cell(65, 19).ch, '┘');
    assert_eq!(c.screen.cell(15, 12).ch, ' ');
    let row_14: String = c.screen.row_text(14).chars().skip(15).collect();
    assert!(row_14.starts_with(&MessagesUk::new().unwrap().text(app::ports::MessageId("str_0ab6_1bcb"), &[]).unwrap()), "{row_14:?}");
}
