//! KOM-232: the intro drawn in full (`spec/intro-credits.md` rules 2 to 6). The opening picture comes in by ScreenTransition's
//! ten patterns (0AB6:0097, `re/decomp/dc8.pas` ScreenTransition), and its last frame is the stand's screen at the first key
//! read (`spec/stand/runs/events-week-2c573412/dumps/00.bin`, 0AB6:0898).
use adapter_terminal::draw::Canvas;
use adapter_terminal::screen::{Cell, Screen};
use adapter_terminal::terminal::drawn_fg;
use app::ports::{Line, MessageError, MessageId, Messages, Param, View};
use std::path::Path;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// The uk column of the committed catalogue parts; R28: like `MessagesUk`, an id it lacks is `UnknownId`.
struct Catalogue(Vec<(String, String)>);
impl Catalogue {
    fn new() -> Self {
        let rows = ["part1.tsv", "part2.tsv", "part3.tsv"]
            .iter()
            .flat_map(|p| std::fs::read_to_string(root().join("spec/catalogue").join(p)).unwrap().lines().skip(1).map(String::from).collect::<Vec<_>>())
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                (f[0].to_string(), f[3].to_string())
            })
            .collect();
        Catalogue(rows)
    }
}
impl Messages for Catalogue {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        assert!(params.is_empty(), "Catalogue: the intro's rows take no parameter, {id:?} got {params:?}");
        self.0.iter().find(|(k, _)| k == id.0).map(|(_, uk)| uk.clone()).ok_or(MessageError::UnknownId(id))
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        panic!("Catalogue: the intro shows no parameter, got {p:?}")
    }
}

/// R28 (PR-232 r1 B1): the stub refuses what `MessagesUk` would format and no intro view passes.
#[test]
#[should_panic(expected = "the intro shows no parameter")]
fn the_stub_refuses_a_parameter_lookup() {
    let _ = Catalogue::new().param(&Param::Text("x".into()));
}

#[test]
#[should_panic(expected = "the intro's rows take no parameter")]
fn the_stub_refuses_a_row_with_parameters() {
    let _ = Catalogue::new().text(MessageId("str_0ab6_083c"), &[Param::Text("x".into())]);
}

#[test]
fn the_stub_rejects_an_unknown_id() {
    let unknown = MessageId("test_unknown_row");
    assert_eq!(Catalogue::new().text(unknown, &[]), Err(MessageError::UnknownId(unknown)));
}

/// The stand's screen at the first key read: each cell's CP866 character as Unicode, `fg = a & 15`, `bg = (a >> 4) & 7`.
/// `original_colour` is set on every cell. It is not in the dump; it is what the remake expects of the picture (R50).
fn stand_screen() -> Vec<Cell> {
    let dump = std::fs::read(root().join("spec/stand/runs/events-week-2c573412/dumps/00.bin")).unwrap();
    let d = screen::decode(&dump).unwrap();
    (0..25).flat_map(|r| d.text[r].chars().zip(d.attrs[r]).map(|(ch, a)| Cell { ch, fg: a & 15, bg: (a >> 4) & 7, original_colour: true }).collect::<Vec<_>>()).collect()
}

fn cells(s: &Screen) -> Vec<Cell> {
    (1..=25).flat_map(|r| (1..=80).map(move |c| s.cell(c, r))).collect()
}

/// A screen before the picture with a different cell in each place: row `r` holds `A`.. in colour `r mod 8`, column 80 blank.
fn before() -> Screen {
    let mut s = Screen::default();
    for r in 1..=25u8 {
        s.colour(r % 8);
        let row: String = (0..79u8).map(|c| char::from(b'A' + c % 26)).collect();
        s.write_at(1, r, &row);
    }
    s
}

/// The transition in `mode` from `before()`: its frames, and the canvas after it.
fn transition(mode: u8) -> (Vec<Screen>, Canvas) {
    let mut canvas = Canvas::default();
    (canvas.screen, canvas.transition_mode) = (before(), mode);
    canvas.show(&View::Text(Line::msg("img_0ab6_205b")), &Catalogue::new()).unwrap();
    (std::mem::take(&mut canvas.frames), canvas)
}

#[derive(Clone, Copy)]
enum Source {
    /// the picture's cell (column, row)
    New(u8, u8),
    /// the cell (column, row) of the screen before
    Old(u8, u8),
}
use Source::{New, Old};

/// Cells after steps 1 and 2, worked by hand from `dc8.pas` 47-127: (mode, step, column, row, where the cell comes from).
const WORKED: [(u8, usize, u8, u8, Source); 44] = [
    // 1: W[1..a] := N[81-a..80]
    (1, 1, 1, 5, New(80, 5)), (1, 1, 2, 5, Old(2, 5)), (1, 2, 1, 5, New(79, 5)), (1, 2, 2, 5, New(80, 5)), (1, 2, 3, 5, Old(3, 5)),
    // 2: W[81-a..80] := N[1..a]
    (2, 1, 80, 4, New(1, 4)), (2, 1, 79, 4, Old(79, 4)), (2, 2, 79, 4, New(1, 4)), (2, 2, 80, 4, New(2, 4)),
    // 3: rows 1..b := N rows 26-b..25
    (3, 1, 7, 1, New(7, 25)), (3, 1, 7, 2, Old(7, 2)), (3, 2, 7, 1, New(7, 24)), (3, 2, 7, 2, New(7, 25)), (3, 2, 7, 3, Old(7, 3)),
    // 4: rows 26-b..25 := N rows 1..b
    (4, 1, 9, 25, New(9, 1)), (4, 1, 9, 24, Old(9, 24)), (4, 2, 9, 24, New(9, 1)), (4, 2, 9, 25, New(9, 2)),
    // 5: each row one cell right, then W[1] := N[81-a]
    (5, 1, 1, 3, New(80, 3)), (5, 1, 2, 3, Old(1, 3)), (5, 2, 1, 3, New(79, 3)), (5, 2, 2, 3, New(80, 3)), (5, 2, 3, 3, Old(1, 3)),
    // 6: each row one cell left, then W[80] := N[a]
    (6, 1, 80, 3, New(1, 3)), (6, 1, 79, 3, Old(80, 3)), (6, 1, 1, 3, Old(2, 3)), (6, 2, 79, 3, New(1, 3)), (6, 2, 80, 3, New(2, 3)),
    // 7: rows one down, then row 1 := N row 26-b
    (7, 1, 5, 1, New(5, 25)), (7, 1, 5, 2, Old(5, 1)), (7, 2, 5, 1, New(5, 24)), (7, 2, 5, 2, New(5, 25)), (7, 2, 5, 3, Old(5, 1)),
    // 8: rows one up, then row 25 := N row b
    (8, 1, 5, 25, New(5, 1)), (8, 1, 5, 24, Old(5, 25)), (8, 2, 5, 24, New(5, 1)), (8, 2, 5, 25, New(5, 2)),
    // 9: odd rows as 1, even rows as 2
    (9, 2, 1, 7, New(79, 7)), (9, 2, 80, 8, New(2, 8)), (9, 2, 1, 8, Old(1, 8)),
    // 10: W[1..a] := N[41-a..40], W[81-a..80] := N[41..40+a]
    (10, 1, 1, 6, New(40, 6)), (10, 1, 80, 6, New(41, 6)), (10, 2, 2, 6, New(40, 6)), (10, 2, 79, 6, New(41, 6)),
];

#[test]
fn each_pattern_moves_the_cells_the_listing_moves_in_steps_1_and_2() {
    let new = stand_screen();
    let old = cells(&before());
    let at = |c: u8, r: u8| (usize::from(r) - 1) * 80 + usize::from(c) - 1;
    for (mode, step, c, r, from) in WORKED {
        let (frames, _) = transition(mode);
        let want = match from {
            New(x, y) => new[at(x, y)],
            Old(x, y) => old[at(x, y)],
        };
        assert_eq!(frames[step - 1].cell(c, r), want, "mode {mode}, step {step}, cell ({c}, {r})");
    }
}

#[test]
fn each_pattern_takes_its_steps_and_ends_on_the_stand_screen() {
    let want = stand_screen();
    for (mode, steps) in (1..=10).zip([80, 80, 25, 25, 80, 80, 25, 25, 80, 40]) {
        let (frames, canvas) = transition(mode);
        assert_eq!(frames.len(), steps, "mode {mode}");
        assert!(cells(&frames[steps - 2]) != want, "mode {mode}: the picture is whole before the last step");
        assert!(cells(frames.last().unwrap()) == want, "mode {mode}: the last frame is not the stand screen");
        assert!(cells(&canvas.screen) == want, "mode {mode}: the canvas is not the stand screen");
    }
}

/// PR-232 r1 QUAL 2: row 1's characters come from the catalogue text; the rest of the row and its colours from the picture.
#[test]
fn row_1_takes_the_catalogue_text() {
    let cells = adapter_terminal::transition::picture("ABC");
    let stand = stand_screen();
    assert_eq!(cells[..3].iter().map(|c| c.ch).collect::<String>(), "ABC");
    assert_eq!((cells[0].fg, cells[0].bg), (stand[0].fg, stand[0].bg));
    assert_eq!(cells[3..], stand[3..]);
}

/// R50 (gap G18): the picture is drawn in the original's attributes, its 62 dark-blue shade cells included, not in R33's.
#[test]
fn the_opening_picture_shows_in_the_originals_colours() {
    let want = stand_screen();
    let r33 = want.iter().filter(|c| c.ch != ' ' && adapter_terminal::terminal::readable(c.fg, c.bg, c.ch) != c.fg).count();
    assert_eq!(r33, 62, "the visible cells R33 would recolour: ▓ in dark blue on black");
    for mode in 1..=10 {
        let (_, canvas) = transition(mode);
        let drawn: Vec<(u8, u8)> = cells(&canvas.screen).into_iter().map(|c| (drawn_fg(c), c.bg)).collect();
        assert!(drawn == want.iter().map(|c| (c.fg, c.bg)).collect::<Vec<_>>(), "mode {mode}");
    }
}

/// A mode outside 1..10 draws nothing (the jump 0AB6:0736 to the tone, 0AB6:081F).
#[test]
fn a_mode_outside_1_to_10_leaves_the_screen() {
    for mode in [0, 11] {
        let (frames, canvas) = transition(mode);
        assert!(frames.is_empty());
        assert!(canvas.screen == before());
    }
}

fn intro(views: &[View]) -> Screen {
    let mut canvas = Canvas::default();
    views.iter().for_each(|v| canvas.show(v, &Catalogue::new()).unwrap());
    canvas.screen
}

fn opening_boxes() -> Vec<View> {
    let titles = ["ds_0108", "ds_010f", "ds_0116", "str_0ab6_084c", "str_0ab6_084c", "str_0ab6_084c", "str_0ab6_084c"];
    (1..=7).zip(titles).map(|(i, t)| View::IntroBox { i, title: Line::msg(t) }).collect()
}

/// Rule 3: box `i` is `DrawWindowBox(4i, i+1, 80-4i, 24-2i)` in colour `i + 1` on `i` (0DB6:06A5), drawn one row lower, on cyan.
#[test]
fn boxes_1_to_7_are_drawn_each_in_its_colours() {
    let s = intro(&opening_boxes());
    assert_eq!(s.cell(1, 1), Cell { ch: ' ', fg: 7, bg: 3, original_colour: false });
    for i in 1..=7u8 {
        // the top-left corner, one row below y1 = i + 1
        assert_eq!(s.cell(4 * i, i + 2), Cell { ch: '┌', fg: i + 1, bg: i & 7, original_colour: false }, "box {i}");
    }
    assert!(s.row_text(3).contains(" Rada "));
    // box 7's top edge, drawn on row 9, carries no title
    assert!((29..=51).all(|c| s.cell(c, 9).ch == '─'));
}

/// Rule 4: step `i` writes `Copy(banner, 16 - i, 15)` at (3, 1) of box 7's inside (29, 10, 51, 10) in colour `i`; the uk
/// banner «    КОМЕРСАНТ» is 13 letters, so steps 1 and 2 write nothing and step 3 writes «Т».
#[test]
fn the_banner_slides_in_from_the_left_one_letter_a_step() {
    let mut views = opening_boxes();
    views.extend((1..=3).map(View::IntroBanner));
    let s = intro(&views);
    assert_eq!(s.cell(31, 10), Cell { ch: 'Т', fg: 3, bg: 7, original_colour: true });
    assert_eq!(s.cell(32, 10).ch, ' ');
    views.extend((4..=15).map(View::IntroBanner));
    let s = intro(&views);
    assert_eq!((31..=43).map(|c| s.cell(c, 10).ch).collect::<String>(), "    КОМЕРСАНТ");
    assert!((31..=43).all(|c| s.cell(c, 10).fg == 15));
}

/// Rule 5: letter `i` at (i + 2, 1) of the window, in colour `(i - 4) mod 6 + 1`, then again in colour 0; a letter past the
/// uk banner's end draws nothing.
#[test]
fn a_frame_lights_its_letter_and_then_draws_it_in_colour_0() {
    let mut views = opening_boxes();
    views.extend((1..=15).map(View::IntroBanner));
    views.push(View::IntroLetter { letter: 11, lit: true });
    let s = intro(&views);
    assert_eq!(s.cell(41, 10), Cell { ch: 'А', fg: 2, bg: 7, original_colour: true });
    views.push(View::IntroLetter { letter: 11, lit: false });
    assert_eq!(intro(&views).cell(41, 10), Cell { ch: 'А', fg: 0, bg: 7, original_colour: true });
    let before = intro(&views);
    views.push(View::IntroLetter { letter: 15, lit: true });
    assert!(intro(&views) == before);
}

/// R47 (`spec/departures.md`, Intro colour animation): the banner and the letter loop keep the original's colours, so every
/// letter of the uk banner lights, as `render` draws it, in a colour that is neither box 7's grey nor the unlit letter's.
#[test]
fn every_letter_lights_visibly_on_box_7s_grey() {
    let mut views = opening_boxes();
    views.extend((1..=15).map(View::IntroBanner));
    // the banner's last step is drawn in its own colour 15
    assert!((35..=43).all(|c| drawn_fg(intro(&views).cell(c, 10)) == 15));
    for letter in 4..=13u8 {
        let col = letter + 30;
        views.push(View::IntroLetter { letter, lit: false });
        let unlit = drawn_fg(intro(&views).cell(col, 10));
        views.push(View::IntroLetter { letter, lit: true });
        let lit = intro(&views).cell(col, 10);
        assert_eq!((lit.bg, drawn_fg(lit)), (7, (letter - 4) % 6 + 1), "letter {letter}");
        assert!(drawn_fg(lit) != 7 && drawn_fg(lit) != unlit, "letter {letter}");
    }
}

/// R33 stays after the intro (PR-259 SPEC 10): in each transition mode, once the closing boxes cover the picture, the banner and
/// the letters, no cell keeps the original's colours; and `render` recolours the notice box's cells below R33's minimum.
#[test]
fn cells_drawn_after_the_intro_keep_r33() {
    for mode in 1..=10 {
        let mut canvas = Canvas::default();
        canvas.transition_mode = mode;
        canvas.show(&View::Text(Line::msg("img_0ab6_205b")), &Catalogue::new()).unwrap();
        assert!(cells(&canvas.screen).iter().all(|c| c.original_colour), "mode {mode}: the picture is drawn");
        let mut views = opening_boxes();
        views.extend((1..=15).map(View::IntroBanner));
        views.extend([View::IntroLetter { letter: 11, lit: true }, View::IntroLetter { letter: 11, lit: false }]);
        views.extend((1..=10).rev().map(View::IntroBoxClose));
        views.into_iter().for_each(|v| canvas.show(&v, &Catalogue::new()).unwrap());
        assert!(cells(&canvas.screen).iter().all(|c| !c.original_colour), "mode {mode}: a cell keeps the original's colours");
        canvas.show(&View::Text(Line::msg("str_0ab6_1a6c")), &Catalogue::new()).unwrap(); // the notice box's `$` fill, brown on cyan (rule 8)
        let recoloured = cells(&canvas.screen).iter().filter(|c| c.ch != ' ' && drawn_fg(**c) != c.fg).count();
        assert!(recoloured > 0, "mode {mode}: R33 recolours no visible cell after the intro");
    }
}

/// Rule 6: boxes 10 down to 1 as `(3i, i+1, 80-3i, 24-i)` with no title in the frame colours 2 on 1; the last is box 1.
#[test]
fn the_closing_boxes_end_with_box_1_in_the_frame_colours() {
    let mut views = opening_boxes();
    views.extend((1..=10).rev().map(View::IntroBoxClose));
    let s = intro(&views);
    assert_eq!(s.cell(3, 3), Cell { ch: '┌', fg: 2, bg: 1, original_colour: false });
    assert_eq!(s.cell(77, 24), Cell { ch: '┘', fg: 2, bg: 1, original_colour: false });
    assert_eq!(s.cell(40, 12), Cell { ch: ' ', fg: 15, bg: 1, original_colour: false });
}

/// The terminal shows each step of the transition, `Delay(50)` apart (0AB6:0881-0895), and then the picture.
#[test]
fn the_terminal_shows_each_step_50_ms_apart() {
    use app::ports::Presenter;
    use std::{cell::RefCell, io::Write, rc::Rc};
    #[derive(Clone, Default)]
    struct Out(Rc<RefCell<Vec<u8>>>);
    impl Write for Out {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let out = Out::default();
    let terminal = adapter_terminal::Terminal::new(Box::new(Catalogue::new()), Box::new(out.clone()));
    terminal.set_transition_mode(3);
    let start = std::time::Instant::now();
    terminal.presenter().show(View::Text(Line::msg("img_0ab6_205b")));
    assert!(start.elapsed() >= std::time::Duration::from_millis(25 * 50));
    // each render starts at the top-left cell
    assert_eq!(String::from_utf8(out.0.borrow().clone()).unwrap().matches("\u{1b}[1;1H").count(), 25 + 1);
}

/// KOM-133 r2 SPEC 1: `DrawWindowBox` sleeps `Delay(50)` in its shadow branch (0DB6:07A3), taken when x2 < 4Fh and y2 < 18h
/// (0DB6:06F2-0701). Boxes 1 to 7 (x2 ≤ 76, y2 ≤ 22) and the closing boxes (x2 ≤ 77, y2 ≤ 23) all take it: 350 ms and 500 ms.
#[test]
fn every_intro_box_sleeps_its_shadow_delay() {
    let terminal = adapter_terminal::Terminal::new(Box::new(Catalogue::new()), Box::new(std::io::sink()));
    let mut presenter = terminal.presenter();
    let timed = |views: Vec<View>, presenter: &mut adapter_terminal::terminal::TerminalPresenter| {
        let start = std::time::Instant::now();
        views.into_iter().for_each(|v| app::ports::Presenter::show(presenter, v));
        start.elapsed()
    };
    let opening = timed(opening_boxes(), &mut presenter);
    assert!(opening >= std::time::Duration::from_millis(350), "{opening:?}");
    let closing = timed((1..=10).rev().map(View::IntroBoxClose).collect(), &mut presenter);
    assert!(closing >= std::time::Duration::from_millis(500), "{closing:?}");
    // the banner draws no box
    assert!(timed((1..=15).map(View::IntroBanner).collect(), &mut presenter) < std::time::Duration::from_millis(50));
}

/// PR-232 r2 SPEC 2-3: a shadowed `DrawWindowBox` is seen in two steps. The frame and shadow are drawn, `Delay(50)` passes, and
/// only then come the title and the inside's ClrScr (0DB6:06EF-0842). So during the delay, box 2's bare outline shows over
/// box 1's inside.
#[test]
fn an_opening_box_shows_its_bare_outline_for_its_delay() {
    let mut canvas = Canvas::default();
    let m = Catalogue::new();
    let boxes = opening_boxes();
    canvas.show(&boxes[0], &m).unwrap();
    assert_eq!(canvas.screen.take_shadow_frames().len(), 1);
    canvas.show(&boxes[1], &m).unwrap();
    let frames = canvas.screen.take_shadow_frames();
    assert_eq!(frames.len(), 1);
    // box 2 is (8, 3, 72, 20), drawn one row lower: its corner (8, 4), its inside from (9, 5)
    assert_eq!(frames[0].cell(8, 4), Cell { ch: '┌', fg: 3, bg: 2, original_colour: false });
    assert_eq!(frames[0].cell(20, 6).bg, 1, "during the delay, the inside is still box 1's");
    assert!(!frames[0].row_text(4).contains("(c)"), "the title comes after the delay");
    assert_eq!(canvas.screen.cell(20, 6).bg, 2, "after it, box 2's inside is cleared");
    assert!(canvas.screen.row_text(4).contains("(c)"));
}

/// Rule 6 with the delay between frame and fill: while closing box `i` waits, box `i + 1`'s ring is still inside it, so the
/// two nested rings show together; after the delay the inside is cleared.
#[test]
fn a_closing_box_shows_two_nested_rings_during_its_delay() {
    let mut canvas = Canvas::default();
    let m = Catalogue::new();
    canvas.show(&View::IntroBoxClose(10), &m).unwrap();
    canvas.screen.take_shadow_frames();
    canvas.show(&View::IntroBoxClose(9), &m).unwrap();
    let frames = canvas.screen.take_shadow_frames();
    assert_eq!(frames.len(), 1);
    // box 10 is (30, 11, 50, 14) and box 9 (27, 10, 53, 15), each drawn one row lower
    assert_eq!((frames[0].cell(27, 11).ch, frames[0].cell(30, 12).ch), ('┌', '┌'), "both rings during the delay");
    assert_eq!(canvas.screen.cell(30, 12).ch, ' ', "box 9's inside is cleared after it");
}

/// MessageBox draws `CenterMessageBox` with `w = 4`, then with the full width (0DB6:09AB, 0DB6:09CF): the small box's outline
/// shows alone for 50 ms, then the full box's outline over the small box, and only then its title and text. On its key the
/// screen comes back and the small box's outline is drawn once more for its 50 ms (0DB6:0A5D) before the screen is restored.
#[test]
fn a_message_box_shows_its_small_box_then_its_outline_then_its_text() {
    let mut canvas = Canvas::default();
    canvas.show(&View::MessageBox { title: Line::msg("str_0ab6_1b2e"), text: Line::msg("str_0ab6_1b59") }, &Catalogue::new()).unwrap();
    let frames = canvas.screen.take_shadow_frames();
    assert_eq!(frames.len(), 2);
    let full_left = canvas.screen.row_text(15).find('┌').unwrap();
    assert!(full_left < 36, "the full box is wider than the small one");
    assert_eq!(frames[0].cell(37, 15).ch, '┌', "the small box's corner, one row below y1 = 14");
    assert_eq!(frames[0].row_text(15).chars().filter(|c| *c == '┌').count(), 1, "the small box alone");
    assert_eq!(frames[0].cell(40, 17).bg, 0, "the small box's inside is not cleared before its delay");
    assert_eq!(frames[1].cell(full_left as u8 + 2, 17).bg, 0, "nor the full box's");
    assert_eq!(frames[1].row_text(15).chars().position(|c| c == '┌'), Some(full_left), "the full box's outline");
    assert!(!frames[1].row_text(17).contains("БІЗНЕС"), "no text before the full box's delay");
    assert!(canvas.screen.row_text(17).contains("БІЗНЕС"));
    let closing = canvas.closing_frames();
    assert_eq!(closing.len(), 1);
    assert_eq!(closing[0].cell(37, 15).ch, '┌');
    assert_eq!(closing[0].cell(38, 17).ch, ' ', "the small box's outline over the screen under the box");
    canvas.close_box();
    assert!(canvas.screen == Screen::default(), "the screen under the box is back");
}
