//! The 80 × 25 text screen with Crt's window, cursor and colours (`spec/departures.md`, Grid size): what `Crt` and the
//! original's drawing helpers do to `B800:0000`, held in memory. Every string goes through `printable::glyphs` here.
pub const COLS: u8 = 80;
pub const ROWS: u8 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    /// CGA colours 0 to 15, with bit 7 for blink (8Fh, 82h and 84h)
    pub fg: u8,
    pub bg: u8,
    /// drawn in `fg` whatever the contrast, exempt from R33 (the intro's banner and letters, R47; the opening picture, R50; the pause's decoration, R58)
    pub original_colour: bool,
}

const BLANK: Cell = Cell { ch: ' ', fg: 7, bg: 0, original_colour: false };

/// The frame characters `frame_chars[1..2]` (DS:017E, DS:0184): top-left, top-right, bottom-right, bottom-left, horizontal,
/// vertical (`DrawFrame`, 0DB6:04AB).
const FRAMES: [[char; 6]; 2] = [['┌', '┐', '┘', '└', '─', '│'], ['╔', '╗', '╝', '╚', '═', '║']];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    cells: Vec<Cell>,
    /// `Window(x1, y1, x2, y2)`, screen columns and rows from 1
    win: (u8, u8, u8, u8),
    /// the cursor, from 1, relative to the window
    x: u8,
    y: u8,
    pub fg: u8,
    pub bg: u8,
    /// what the next writes set in `Cell::original_colour`
    pub original_colour: bool,
    /// `frame_text_colour` DS:48E5, `frame_background` DS:48E6, `frame_title_colour` DS:48E7, `frame_style` DS:48E8
    pub frame_fg: u8,
    pub frame_bg: u8,
    pub title_fg: u8,
    pub frame_style: u8,
    /// The screen at each shadow branch's `Delay(50)` drawn and not yet shown (0DB6:07A3); not part of what the screen shows.
    shadow_frames: ShadowFrames,
}

/// Screens to show 50 ms each before this one; two screens never differ by them: they are a debt of display, not content.
#[derive(Clone, Debug, Default)]
struct ShadowFrames(Vec<Screen>);
impl PartialEq for ShadowFrames {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for ShadowFrames {}

impl Default for Screen {
    fn default() -> Self {
        // the start values of MAIN (0000:5AC6-5AD5)
        Screen {
            cells: vec![BLANK; usize::from(COLS) * usize::from(ROWS)],
            win: (1, 1, COLS, ROWS),
            x: 1,
            y: 1,
            fg: 7,
            bg: 0,
            original_colour: false,
            frame_fg: 2,
            frame_bg: 1,
            title_fg: 15,
            frame_style: 1,
            shadow_frames: ShadowFrames(Vec::new()),
        }
    }
}

impl Screen {
    /// The cell at screen column `col`, row `row` (from 1).
    pub fn cell(&self, col: u8, row: u8) -> Cell {
        self.cells[index(col, row)]
    }

    /// The cell at screen column `col`, row `row` (from 1) set to `c`, as a write into `B800:0000` does: no window, no cursor.
    pub(crate) fn set_cell(&mut self, col: u8, row: u8, c: Cell) {
        self.cells[index(col, row)] = c;
    }

    /// Row `row` as text.
    pub fn row_text(&self, row: u8) -> String {
        (1..=COLS).map(|c| self.cell(c, row).ch).collect()
    }

    /// The cursor in screen columns and rows, from 1.
    pub fn cursor(&self) -> (u8, u8) {
        (self.win.0 + self.x - 1, self.win.1 + self.y - 1)
    }

    /// `Crt.WhereX` and `Crt.WhereY`: the cursor in window columns and rows, from 1.
    pub fn where_xy(&self) -> (u8, u8) {
        (self.x, self.y)
    }

    /// The cells of `from` copied in, as a `Move` into `B800:0000` does: the window, the cursor and the colours stay.
    pub fn put_cells(&mut self, from: &Screen) {
        self.cells.clone_from(&from.cells);
    }

    /// Cell `n` of the page (1 to 2000, row by row) written straight into video memory as `ch` with `attribute` (background in
    /// bits 4 to 6, foreground in bits 0 to 3), as the pause does (0000:58E7-5940): no window, no cursor, no colour change. The
    /// cell keeps the original's attribute, exempt from R33 (R58).
    pub fn put_cell(&mut self, n: usize, ch: char, attribute: u8) {
        self.cells[n - 1] = Cell { ch, fg: attribute & 15, bg: (attribute >> 4) & 7, original_colour: true };
    }

    /// Every cell, row by row, as a move of 4000 bytes into `B800:0000` sets them: the window, the cursor and the colours stay.
    pub(crate) fn set_cells(&mut self, cells: &[Cell]) {
        self.cells.copy_from_slice(cells);
    }

    /// The screen as it stood at each shadow `Delay(50)` (0DB6:07A3) drawn since the last call: a box's frame and shadow, before
    /// its title and its inside. The terminal shows each for 50 ms.
    pub fn take_shadow_frames(&mut self) -> Vec<Screen> {
        std::mem::take(&mut self.shadow_frames.0)
    }

    /// `Crt.Window`: out-of-screen corners are clamped; the cursor goes home.
    pub fn window(&mut self, x1: u8, y1: u8, x2: u8, y2: u8) {
        self.win = (x1.clamp(1, COLS), y1.clamp(1, ROWS), x2.clamp(x1.clamp(1, COLS), COLS), y2.clamp(y1.clamp(1, ROWS), ROWS));
        self.goto(1, 1);
    }

    /// `Crt.GotoXY`: a position outside the window is ignored (1400:021F-0239).
    pub fn goto(&mut self, x: u8, y: u8) {
        let (x1, y1, x2, y2) = self.win;
        if (1..=x2 - x1 + 1).contains(&x) && (1..=y2 - y1 + 1).contains(&y) {
            self.x = x;
            self.y = y;
        }
    }

    pub fn colour(&mut self, fg: u8) {
        self.fg = fg;
    }

    /// `Crt.TextBackground`: only bits 0 to 2 are kept (1400:0273), so 15 is 7, grey.
    pub fn background(&mut self, bg: u8) {
        self.bg = bg & 7;
    }

    /// `ClrScr`: the window in the background colour, cursor home.
    pub fn clear(&mut self) {
        self.fill(' ');
    }

    /// `FillWindow(ch)` (0DB6:5AAB), and `ClrScr` with a blank. Crate-private: its callers pass constants, so it skips the filter.
    pub(crate) fn fill(&mut self, ch: char) {
        let (x1, y1, x2, y2) = self.win;
        for row in y1..=y2 {
            for col in x1..=x2 {
                self.cells[index(col, row)] = Cell { ch, fg: self.fg, bg: self.bg, original_colour: self.original_colour };
            }
        }
        self.goto(1, 1);
    }

    /// `ClrEol`: from the cursor to the window's right edge.
    pub fn clear_to_end(&mut self) {
        let (col, row) = self.cursor();
        for c in col..=self.win.2 {
            self.cells[index(c, row)] = Cell { ch: ' ', fg: self.fg, bg: self.bg, original_colour: self.original_colour };
        }
    }

    /// `Write(s)` at the cursor, through `printable::glyphs`. As soon as the window's last column is written the cursor goes to
    /// its left edge on the next row (1400:0526-0534, 1400:04A4-04B0).
    pub fn write(&mut self, s: &str) {
        for ch in printable::glyphs(s).chars() {
            let (col, row) = self.cursor();
            self.cells[index(col, row)] = Cell { ch, fg: self.fg, bg: self.bg, original_colour: self.original_colour };
            if col == self.win.2 {
                self.x = 1;
                self.line_feed();
            } else {
                self.x += 1;
            }
        }
    }

    /// Crt's line feed (1400:04D4): the next row, or on the window's last row the window scrolls up one row and the new last
    /// row is blank in the current colours (INT 10h AX=0601h, BH=TextAttr, 1400:04DC-04EF).
    fn line_feed(&mut self) {
        let (x1, y1, x2, y2) = self.win;
        if self.cursor().1 < y2 {
            self.y += 1;
            return;
        }
        for row in y1..y2 {
            for col in x1..=x2 {
                self.cells[index(col, row)] = self.cells[index(col, row + 1)];
            }
        }
        for col in x1..=x2 {
            self.cells[index(col, y2)] = Cell { ch: ' ', fg: self.fg, bg: self.bg, original_colour: self.original_colour };
        }
    }

    /// Backspace in Crt's line editor, BS, space, BS (1400:03EF-03FB): one column back and blanked. At the window's left edge BS
    /// does not move (1400:04B9-04BD), so the cell under the cursor is blanked and the cursor stays.
    pub fn back(&mut self) {
        self.x = self.x.max(2) - 1;
        let (col, row) = self.cursor();
        self.cells[index(col, row)] = Cell { ch: ' ', fg: self.fg, bg: self.bg, original_colour: self.original_colour };
    }

    /// `WriteLn`: CR LF, the cursor to column 1 and a line feed, which scrolls on the window's last row (1400:0474-0479).
    pub fn newline(&mut self) {
        self.x = 1;
        self.line_feed();
    }

    /// `WriteAt(x, y, s)` (0DB6:0458).
    pub fn write_at(&mut self, x: u8, y: u8, s: &str) {
        self.goto(x, y);
        self.write(s);
    }

    /// `DrawWindowBox(x1, y1, x2, y2, title)` (0DB6:0662): the frame in the frame colours, in `Window(1, 2, 80, 25)`, so one
    /// row below the given one; the drop shadow when it fits; the title centred on the top edge; then the inside is the window,
    /// cleared. At the shadow's `Delay(50)` (0DB6:07A3) the screen is kept for the terminal to show (`take_shadow_frames`).
    pub fn window_box(&mut self, x1: u8, y1: u8, x2: u8, y2: u8, title: &str) {
        self.window(1, 2, COLS, ROWS);
        self.colour(self.frame_fg);
        self.background(self.frame_bg);
        self.frame(x1, y1, x2, y2);
        if x2 < 0x4F && y2 < 0x18 {
            // ShadeCell: attribute 7 at absolute cells (0DB6:06F2-079D)
            for col in x1 + 2..=x2 + 2 {
                self.shade(col, y2 + 2);
            }
            for row in y1 + 2..=y2 + 1 {
                self.shade(x2 + 1, row);
                self.shade(x2 + 2, row);
            }
            let mut at_delay = self.clone();
            at_delay.shadow_frames.0.clear();
            self.shadow_frames.0.push(at_delay);
        }
        self.colour(self.title_fg);
        if !title.is_empty() {
            let title = format!(" {title} ");
            let len = title.chars().count() as i32;
            let x = i32::from(x1) + (i32::from(x2) - i32::from(x1) - len) / 2;
            self.write_at(x.clamp(1, i32::from(COLS)) as u8, y1, &title);
        }
        self.window(x1 + 1, y1 + 2, x2 - 1, y2);
        self.clear();
    }

    fn frame(&mut self, x1: u8, y1: u8, x2: u8, y2: u8) {
        let [tl, tr, br, bl, h, v] = FRAMES[usize::from(self.frame_style.clamp(1, 2)) - 1];
        let put = |s: &mut Screen, x: u8, y: u8, c: char| s.write_at(x, y, &c.to_string());
        put(self, x1, y1, tl);
        put(self, x2, y1, tr);
        put(self, x2, y2, br);
        put(self, x1, y2, bl);
        for x in x1 + 1..x2 {
            put(self, x, y1, h);
            put(self, x, y2, h);
        }
        for y in y1 + 1..y2 {
            put(self, x1, y, v);
            put(self, x2, y, v);
        }
    }

    fn shade(&mut self, col: u8, row: u8) {
        if (1..=COLS).contains(&col) && (1..=ROWS).contains(&row) {
            let c = &mut self.cells[index(col, row)];
            (c.fg, c.bg, c.original_colour) = (7, 0, false);
        }
    }
}

fn index(col: u8, row: u8) -> usize {
    (usize::from(row) - 1) * usize::from(COLS) + usize::from(col) - 1
}
