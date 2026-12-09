use adapter_messages::MessagesUk;
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::{Cell, Screen};
use adapter_terminal::terminal::drawn_fg;
use app::ports::View;

fn want_rows() -> [String; 8] {
    let pad = |before: usize, text: &str| format!("{}{text}{}", " ".repeat(before), " ".repeat(47 - before - text.chars().count()));
    [
        pad(14, "       Автор       "),
        pad(14, "   Харченко В.А.   "),
        pad(14, "  тел.  443-01-54  "),
        pad(14, "    КИЇВ   1991    "),
        " ".repeat(47),
        pad(2, "Ремастер і переклад: Михайло Кулаков, 2026"),
        pad(10, "github.com/mykhailokulakov"),
        " ".repeat(47),
    ]
}

fn main_screen() -> Canvas {
    let mut c = Canvas::default();
    c.screen.background(1);
    c.screen.colour(14);
    for row in 1..=25 {
        c.screen.write_at(1, row, &"x".repeat(80)[..if row == 25 { 79 } else { 80 }]);
    }
    c
}

fn text_at(s: &Screen, col: u8, row: u8, len: u8) -> String {
    (col..col + len).map(|c| s.cell(c, row).ch).collect()
}

fn changed(s: &Screen, before: &Screen) -> Vec<(u8, u8)> {
    (1..=25).flat_map(|r| (1..=80).map(move |c| (c, r))).filter(|&(c, r)| s.cell(c, r) != before.cell(c, r)).collect()
}

#[test]
fn at_the_key_wait_the_box_covers_rows_8_to_16() {
    let mut c = main_screen();
    let before = c.screen.clone();
    c.show(&View::AuthorBox { bottom: 16 }, &MessagesUk::new().unwrap()).unwrap();
    let s = &c.screen;
    for (row, want) in (8..=15).zip(want_rows()) {
        assert_eq!(text_at(s, 16, row, 47), want, "row {row}");
    }
    assert_eq!(text_at(s, 30, 8, 19), "       Автор       ", "the original's rows keep columns 30 to 48");
    for row in 8..=15 {
        for col in 16..=62 {
            let k = s.cell(col, row);
            let (fg, shown) = if k.ch.is_ascii_digit() { (15, 15) } else { (2, 7) };
            assert_eq!((k.fg, k.bg, k.original_colour, drawn_fg(k)), (fg, 1, false, shown), "({col}, {row}) {:?}", k.ch);
        }
    }
    let shadow: Vec<(u8, u8)> = (17..=63).map(|col| (col, 16)).chain((9..=15).map(|row| (63, row))).collect();
    for &(col, row) in &shadow {
        assert_eq!(s.cell(col, row), Cell { fg: 7, bg: 0, ..before.cell(col, row) }, "shadow ({col}, {row})");
    }
    let mut want: Vec<(u8, u8)> = (8..=15).flat_map(|r| (16..=62).map(move |c| (c, r))).chain(shadow).collect();
    want.sort_by_key(|&(c, r)| (r, c));
    assert_eq!(changed(s, &before), want, "column 16 of row 16 and column 63 of row 8 stay");
}

#[test]
fn rows_below_the_screen_are_not_drawn() {
    let m = MessagesUk::new().unwrap();
    let mut c = main_screen();
    let before = c.screen.clone();
    c.show(&View::AuthorBox { bottom: 34 }, &m).unwrap();
    assert!(changed(&c.screen, &before).is_empty());
    c.show(&View::AuthorBoxOff, &m).unwrap();
    c.show(&View::AuthorBox { bottom: 28 }, &m).unwrap();
    for (row, want) in (20..=25).zip(want_rows()) {
        assert_eq!(text_at(&c.screen, 16, row, 47), want, "row {row}");
    }
    assert!(changed(&c.screen, &before).iter().all(|&(col, row)| (20..=25).contains(&row) && (16..=63).contains(&col)));
}

#[test]
fn the_box_comes_off_cell_for_cell() {
    let m = MessagesUk::new().unwrap();
    let mut c = main_screen();
    let before = c.screen.clone();
    for bottom in (16..=34).rev() {
        c.show(&View::AuthorBox { bottom }, &m).unwrap();
        c.show(&View::AuthorBoxOff, &m).unwrap();
        assert!(changed(&c.screen, &before).is_empty(), "after bottom {bottom}");
    }
}

#[test]
fn bottom_row_9_is_the_highest_box_drawn() {
    let mut c = main_screen();
    c.show(&View::AuthorBox { bottom: 9 }, &MessagesUk::new().unwrap()).unwrap();
    assert_eq!(text_at(&c.screen, 16, 1, 47), want_rows()[0]);
}

#[test]
#[should_panic]
fn bottom_row_8_cannot_be_drawn() {
    let mut c = main_screen();
    c.show(&View::AuthorBox { bottom: 8 }, &MessagesUk::new().unwrap()).unwrap();
}
