//! KOM-212 (R43 item 2, `spec/departures.md` «Notice box»): the notice's first sentence is on one row of Window (11, 3, 69, 10),
//! centred, and the lines below move up by one, keeping the original's one empty row before «<< Телефон…».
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
    // the inside of the box, columns 11 to 69
    let inside = |row: u8| c.screen.row_text(row).chars().chain(std::iter::repeat(' ')).skip(10).take(59).collect::<String>();
    // 56 columns centred in 59: one blank before, two after
    assert_eq!(inside(4), " КОМЕРСАНТ - некомерційна програма, вільна для поширення.  ");
    assert_eq!(inside(5).trim(), "Будемо вдячні Вам за Ваші пропозиції та зауваження");
    assert_eq!(inside(6).trim(), "");
    assert_eq!(inside(7).trim(), "<< Телефон для зв'язку >>");
    assert_eq!(inside(8).trim(), "(044) 443-01-54  Rada Ltd.  КИЇВ");
    assert_eq!(inside(9).trim(), "");
    // «КОМЕРСАНТ -» red (12), the rest cyan (3), as before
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

/// R46 and R51 (`spec/departures.md`, Remaster credit): the box is Window (11, 3, 69, 12), two rows taller than the
/// original's. After the original's lines, which are unchanged, comes a blank row (window row 7), the credit (rows 8 and 9,
/// centred, in the box's cyan) and a blank row (row 10) that holds the lower corner marks.
#[test]
fn the_remaster_credit_has_a_blank_row_before_and_after_it() {
    let c = shown(&[&NOTICE[..], &CREDITS[..]].concat());
    // the original's lines alone, drawn before R51, give screen rows 3 to 8 (window rows 1 to 6) as they were
    let original = shown(&NOTICE);
    for row in 3..=8u8 {
        assert_eq!(c.screen.row_text(row), original.screen.row_text(row), "row {row}");
    }
    let inside = |row: u8| c.screen.row_text(row).chars().chain(std::iter::repeat(' ')).skip(10).take(59).collect::<String>();
    // window row 7 (screen 9) blank; 42 columns centred in 59: eight blanks before, nine after; 26: sixteen and seventeen
    assert_eq!(inside(9), " ".repeat(59));
    assert_eq!(inside(10), format!("{}Ремастер і переклад: Михайло Кулаков, 2026{}", " ".repeat(8), " ".repeat(9)));
    assert_eq!(inside(11), format!("{}github.com/mykhailokulakov{}", " ".repeat(16), " ".repeat(17)));
    // window row 10 (screen 12): the corner marks at window columns 2 and 58 (screen 12 and 68), nothing else
    assert_eq!(inside(12), format!(" ○{}○ ", " ".repeat(55)));
    // the box's black field covers screen rows 3 to 12, columns 11 to 69; window row 8 holds no corner mark any more
    for row in 3..=12u8 {
        for col in 11..=69u8 {
            assert_eq!(c.screen.cell(col, row).bg, 0, "({col}, {row})");
        }
    }
    assert_eq!((c.screen.cell(19, 10).fg, c.screen.cell(27, 11).fg), (3, 3));
    // outside the box, the `$` field is untouched
    for row in 2..=24u8 {
        for col in 2..=79u8 {
            if !((3..=12).contains(&row) && (11..=69).contains(&col)) {
                assert_eq!(c.screen.cell(col, row).ch, '$', "({col}, {row})");
            }
        }
    }
}

/// R51 (coordinator, R31, KOM-262 Q1): «Бюрократ» opens at DrawWindowBox (15, 12, 65, 18), two rows below the original's
/// (15, 10, 65, 16), so it covers none of the taller box: its frame is on screen rows 13 to 19 (DrawWindowBox draws one row
/// down), and its lines stay where they were inside it, the first on the row under the top edge.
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
    // `Write('Игрок ')` at the inside's first cell, (x1 + 1, y1 + 2) on the screen
    let row_14: String = c.screen.row_text(14).chars().skip(15).collect();
    assert!(row_14.starts_with(&MessagesUk::new().unwrap().text(app::ports::MessageId("str_0ab6_1bcb"), &[]).unwrap()), "{row_14:?}");
}
