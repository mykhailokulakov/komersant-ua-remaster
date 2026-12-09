use adapter_terminal::screen::Screen;
use adapter_terminal::terminal::{readable, render};

const VGA: [(u8, u8, u8); 16] = [
    (0x00, 0x00, 0x00),
    (0x00, 0x00, 0xAA),
    (0x00, 0xAA, 0x00),
    (0x00, 0xAA, 0xAA),
    (0xAA, 0x00, 0x00),
    (0xAA, 0x00, 0xAA),
    (0xAA, 0x55, 0x00),
    (0xAA, 0xAA, 0xAA),
    (0x55, 0x55, 0x55),
    (0x55, 0x55, 0xFF),
    (0x55, 0xFF, 0x55),
    (0x55, 0xFF, 0xFF),
    (0xFF, 0x55, 0x55),
    (0xFF, 0x55, 0xFF),
    (0xFF, 0xFF, 0x55),
    (0xFF, 0xFF, 0xFF),
];

fn luminance(c: u8) -> f64 {
    let lin = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = VGA[usize::from(c)];
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

fn contrast(a: u8, b: u8) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn distance(a: u8, b: u8) -> i32 {
    let (p, q) = (VGA[usize::from(a)], VGA[usize::from(b)]);
    [(p.0, q.0), (p.1, q.1), (p.2, q.2)].iter().map(|&(u, v)| (i32::from(u) - i32::from(v)).pow(2)).sum()
}

fn expected(fg: u8, bg: u8, min: f64) -> u8 {
    if contrast(fg, bg) >= min {
        fg
    } else if contrast(7, bg) >= min {
        7
    } else {
        (0..16u8).filter(|&c| contrast(c, bg) >= min).min_by_key(|&c| (distance(c, fg), c)).unwrap()
    }
}

#[test]
fn every_foreground_background_pair_is_readable() {
    for (ch, min) in [
        ('x', 4.5),
        ('Б', 4.5),
        ('\u{24ff}', 4.5),
        ('\u{25a0}', 4.5),
        ('─', 3.0),
        ('│', 3.0),
        ('╔', 3.0),
        ('▒', 3.0),
        ('█', 3.0),
        ('▄', 3.0),
        ('\u{259f}', 3.0),
    ] {
        for bg in 0..8u8 {
            for fg in 0..16u8 {
                let got = readable(fg, bg, ch);
                assert_eq!(got, expected(fg, bg, min), "{ch:?}: fg {fg} on bg {bg}");
                assert!(contrast(got, bg) >= min, "{ch:?}: fg {fg} on bg {bg} gives {got} at {:.2}:1", contrast(got, bg));
            }
        }
    }
}

#[test]
fn a_frame_cell_keeps_a_colour_that_text_of_the_same_attribute_loses() {
    assert!((3.0..4.5).contains(&contrast(2, 1)));
    assert_eq!(readable(2, 1, '║'), 2);
    assert_eq!(readable(2, 1, 'x'), 7);
    let mut s = Screen::default();
    s.background(1);
    s.colour(2);
    s.write_at(1, 1, "║x");
    let mut out = Vec::new();
    render(&s, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("\u{1b}[38;5;2m\u{1b}[48;5;4m║\u{1b}[38;5;7m\u{1b}[48;5;4mx"), "{text:?}");
}

#[test]
fn black_on_blue_is_light_grey_on_blue() {
    assert!(contrast(0, 1) < 4.5);
    assert_eq!(readable(0, 1, 'x'), 7);
}

#[test]
fn the_chart_line_renders_light_grey_on_blue() {
    let mut s = Screen::default();
    s.background(1);
    s.colour(0);
    s.write_at(1, 1, "x");
    let mut out = Vec::new();
    render(&s, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("\u{1b}[38;5;7m\u{1b}[48;5;4mx"), "{text:?}");
    assert_eq!((s.cell(1, 1).fg, s.cell(1, 1).bg), (0, 1), "the screen keeps the original's attribute");
}

#[test]
fn literal_outcomes_pin_the_palette() {
    let on_black = [7, 7, 2, 3, 7, 7, 7, 7, 7, 7, 10, 11, 12, 13, 14, 15];
    let on_blue = [7, 7, 7, 3, 7, 7, 7, 7, 7, 7, 10, 11, 7, 13, 14, 15];
    for fg in 0..16u8 {
        assert_eq!(readable(fg, 0, 'x'), on_black[usize::from(fg)], "fg {fg} on black");
        assert_eq!(readable(fg, 1, 'x'), on_blue[usize::from(fg)], "fg {fg} on blue");
    }
    let changes = [
        (4, 7, 'x', 0),
        (4, 3, 'x', 0),
        (5, 3, 'x', 1),
        (9, 0, 'x', 7),
        (6, 3, '$', 0),
        (4, 1, 'x', 7),
        (0, 1, 'x', 7),
        (8, 1, '█', 7),
        (8, 1, '▄', 7),
        (2, 1, '─', 2),
        (2, 1, '║', 2),
        (15, 1, '▒', 15),
        (3, 2, '─', 1),
        (15, 2, 'x', 0),
        (4, 3, '─', 0),
        (15, 3, 'x', 1),
    ];
    for (fg, bg, ch, drawn) in changes {
        assert_eq!(readable(fg, bg, ch), drawn, "{ch:?} fg {fg} on bg {bg}");
    }
}
