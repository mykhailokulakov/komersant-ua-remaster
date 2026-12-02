//! KOM-248 (AD1, R): the toolkit advert's two screens (`spec/intro-credits.md` rule 18, 0DB6:61CC) drawn into the 80 × 25
//! buffer with the embedded uk catalogue. The expected rows are worked out by hand from the listing: `DrawWindow(x1, y1, x2, y2)`
//! draws its frame on screen rows y1 + 1 to y2 + 1 and leaves `Window(x1 + 1, y1 + 2, x2 - 1, y2)` (0DB6:0822-0DB6:083D);
//! `WriteStyledLine` writes three blanks first in mode 1, then `pad` blanks (the byte pushed before each call), then the text
//! and `WriteLn`. The texts are the catalogue's uk column, typed here.
use adapter_messages::MessagesUk;
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::Screen;
use adapter_terminal::terminal::drawn_fg;
use app::ports::View;

/// Screen 1: (lead + pad, uk text) per row of the window, rows 4 to 21; `None` is the bare `WriteLn`.
const OFFER: [(usize, Option<&str>); 18] = [
    (3, Some("SoftMaker Tools! - це потужне інструментальне середовище розробника")),
    (3 + 19, Some("у середовищі Turbo Pascal")),
    (3 + 2, Some("Використовуючи процедури та функції SoftMaker Tools!, Ви - ")),
    (3 + 3, Some("- Прискорите розробку програм у десятки разів")),
    (3 + 3, Some("- Надасте програмам професійного вигляду,")),
    (3 + 5, Some("а це для комерційних програм вкрай важливо;")),
    (3 + 3, Some("- Отримаєте доступ до апаратних можливостей ПК,")),
    (3 + 5, Some("це може Вам запропонувати ТІЛЬКИ SoftMaker Tools!")),
    (3, Some("Робота з вікнами та псевдовікнами. Підтримка \"Миші\". Система меню.")),
    (3, Some("Робота з екраном: скролінг, перетворення, перенесення, запис")),
    (3, Some("як усього екрана, так і окремих блоків.")),
    (3 + 8, Some("Нові типи змінних Screen та Bit.")),
    (3, Some("Підтримка розширеної математики, зокрема й з комплексними")),
    (3, Some("числами. Системні ресурси ПК - визначення його типу")),
    (3, Some("та різних характеристик зсередини програми - такі можливості")),
    (3, Some("з усіх наявних систем може запропонувати")),
    (0, None),
    (3 + 16, Some("ТІЛЬКИ    SoftMaker Tools!")),
];
const CONTACT: &str = "                Rada Ltd., Kyiv  (044) 443-01-54";
/// Screen 2: (pad, uk text), window rows 5 to 12 (no lead in mode 0).
const PROGRAMS: [(usize, &str); 8] = [
    (0, "ПРОГРАМИ:"),
    (3, "RadaUtil : потужний пакет утиліт для екранів (слайдів)"),
    (3, "ScreenMaker : псевдографічний редактор для розробки зовнішнього"),
    (17, "вигляду Ваших програм, заставок та Help-екранів"),
    (17, "та слайдофільмів (рекламних, навчальних та ін."),
    (17, "в символьному режимі - Не Має Аналогів"),
    (3, "Dr. GoodBye : програма завершення роботи з комп'ютером"),
    (3, "Boy, Help та багато інших програм..."),
];

fn text_at(s: &Screen, col: u8, row: u8, len: u8) -> String {
    (col..col + len).map(|c| s.cell(c, row).ch).collect()
}

/// `text` from the left of `width` columns, blank-padded.
fn row(lead: usize, text: &str, width: usize) -> String {
    let t = format!("{}{text}", " ".repeat(lead));
    format!("{t}{}", " ".repeat(width - t.chars().count()))
}

/// The colour `WriteStyledLine` sets for `ch` (0DB6:5C01-5C4E): mode 1 digits 0, `A`..`z` and `!` 2, the rest 14; mode 0
/// digits 0, letters 6, the rest 0.
fn class_colour(ch: char, mode1: bool) -> u8 {
    match (ch, mode1) {
        ('0'..='9', _) => 0,
        ('A'..='z' | '!', true) => 2,
        ('A'..='z' | '!', false) => 6,
        (_, true) => 14,
        (_, false) => 0,
    }
}

fn shown() -> Canvas {
    let mut c = Canvas::default();
    c.show(&View::ToolkitAdvert, &MessagesUk::new().unwrap()).unwrap();
    c
}

#[test]
fn screen_1_shows_every_line_in_its_window() {
    let c = shown();
    let s = &c.screen;
    assert_eq!(text_at(s, 28, 3, 23), " Rada Ltd. Пропонує... ", "the title centred on the top edge, row 3");
    assert_eq!((s.cell(4, 3).ch, s.cell(76, 23).ch), ('┌', '┘'), "the frame on rows 3 to 23, columns 4 to 76");
    for (r, (lead, text)) in (4..).zip(OFFER) {
        assert_eq!(text_at(s, 5, r, 71), row(lead, text.unwrap_or(""), 71), "row {r}");
    }
    assert_eq!(text_at(s, 5, 22, 71), row(0, CONTACT, 71), "the contact line, last row, no WriteLn");
    for (col, r) in [(1, 1), (80, 25), (2, 24), (40, 1)] {
        assert_eq!((s.cell(col, r).ch, s.cell(col, r).fg, s.cell(col, r).bg), ('▓', 6, 2), "the fill at ({col}, {r})");
    }
}

/// Every text cell keeps its class colour on the frame background 1 (blue), and R33 (R49 item 5) draws below 4.5:1 in light
/// grey: black digits and the black contact line (1.64:1) and green letters (4.27:1) turn 7, yellow stays.
#[test]
fn screen_1_colours_each_character_by_its_class() {
    let c = shown();
    let s = &c.screen;
    for (r, (lead, text)) in (4..).zip(OFFER) {
        for (i, ch) in text.unwrap_or("").chars().enumerate() {
            let k = s.cell(5 + (lead + i) as u8, r);
            let want = class_colour(ch, true);
            let drawn = if want == 14 { 14 } else { 7 };
            assert_eq!((k.ch, k.fg, k.bg, k.original_colour, drawn_fg(k)), (ch, want, 1, false, drawn), "({}, {r})", 5 + lead + i);
        }
    }
    let contact = s.cell(5 + 16, 22);
    assert_eq!((contact.ch, contact.fg, drawn_fg(contact)), ('R', 0, 7), "the contact line is plain colour 0, not styled");
}

fn shown_more() -> Canvas {
    let mut c = shown();
    c.show(&View::ToolkitAdvertMore, &MessagesUk::new().unwrap()).unwrap();
    c
}

/// R63: all eight lines stay in view; the original's window (3, 3, 77, 12) has 8 rows inside, so its eighth `WriteLn` scrolled
/// «ПРОГРАМИ:» out. The window ends one row lower: frame rows 4 to 14, lines on rows 5 to 12, row 13 blank.
#[test]
fn screen_2_shows_all_eight_lines() {
    let s = &shown_more().screen;
    assert_eq!(text_at(s, 34, 4, 11), " КРІМ ТОГО ", "the title on the top edge, row 4");
    assert_eq!((s.cell(3, 4).ch, s.cell(77, 14).ch), ('┌', '┘'), "the frame on rows 4 to 14, columns 3 to 77");
    for (r, (pad, text)) in (5..).zip(PROGRAMS) {
        assert_eq!(text_at(s, 4, r, 73), row(pad, text, 73), "row {r}");
    }
    assert_eq!(text_at(s, 4, 13, 73), " ".repeat(73), "row 13 is the blank the last WriteLn moved to");
}

/// Frame background 3 (cyan) and title colour 4 (0DB6:6328-632D); mode 0: letters 6 (brown, 1.83:1 on cyan, redrawn by R33),
/// the rest 0 (black, which passes).
#[test]
fn screen_2_colours_each_character_by_its_class() {
    let s = &shown_more().screen;
    for (r, (pad, text)) in (5..).zip(PROGRAMS) {
        for (i, ch) in text.chars().enumerate() {
            let k = s.cell(4 + (pad + i) as u8, r);
            let want = class_colour(ch, false);
            assert_eq!((k.ch, k.fg, k.bg, k.original_colour), (ch, want, 3, false), "({}, {r})", 4 + pad + i);
            assert_eq!(drawn_fg(k), 0, "({}, {r}): brown and black on cyan both draw black", 4 + pad + i);
        }
    }
}

/// R33's pass over what is not text: the `▓` fill (6 on 2) draws black; screen 1's frame (2 on 1) stays green and its title
/// (15 on 1) white; screen 2's frame (2 on 3, 1.09:1) and title (4 on 3, 2.71:1) draw black. Each cell keeps the original's
/// attribute.
#[test]
fn the_fill_frames_and_titles_draw_as_r33_gives() {
    let one = shown();
    let s = &one.screen;
    let drawn = |s: &Screen, col: u8, row: u8| {
        let k = s.cell(col, row);
        (k.ch, k.fg, k.bg, drawn_fg(k))
    };
    assert_eq!(drawn(s, 1, 1), ('▓', 6, 2, 0), "the fill");
    assert_eq!(drawn(s, 4, 3), ('┌', 2, 1, 2), "screen 1's frame");
    assert_eq!(drawn(s, 29, 3), ('R', 15, 1, 15), "screen 1's title");
    let two = shown_more();
    let s = &two.screen;
    assert_eq!(drawn(s, 3, 4), ('┌', 2, 3, 0), "screen 2's frame");
    assert_eq!(drawn(s, 35, 4), ('К', 4, 3, 0), "screen 2's title");
}
