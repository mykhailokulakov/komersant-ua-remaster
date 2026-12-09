pub const COLS: u8 = 80;
pub const ROWS: u8 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: u8,
    pub bg: u8,
    pub original_colour: bool,
}

const BLANK: Cell = Cell { ch: ' ', fg: 7, bg: 0, original_colour: false };

const FRAMES: [[char; 6]; 2] = [['┌', '┐', '┘', '└', '─', '│'], ['╔', '╗', '╝', '╚', '═', '║']];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    cells: Vec<Cell>,
    win: (u8, u8, u8, u8),
    x: u8,
    y: u8,
    pub fg: u8,
    pub bg: u8,
    pub original_colour: bool,
    pub frame_fg: u8,
    pub frame_bg: u8,
    pub title_fg: u8,
    pub frame_style: u8,
    shadow_frames: ShadowFrames,
}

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
    pub fn cell(&self, col: u8, row: u8) -> Cell {
        self.cells[index(col, row)]
    }

    pub(crate) fn set_cell(&mut self, col: u8, row: u8, c: Cell) {
        self.cells[index(col, row)] = c;
    }

    pub fn row_text(&self, row: u8) -> String {
        (1..=COLS).map(|c| self.cell(c, row).ch).collect()
    }

    pub fn cursor(&self) -> (u8, u8) {
        (self.win.0 + self.x - 1, self.win.1 + self.y - 1)
    }

    pub fn where_xy(&self) -> (u8, u8) {
        (self.x, self.y)
    }

    pub fn put_cells(&mut self, from: &Screen) {
        self.cells.clone_from(&from.cells);
    }

    pub fn put_cell(&mut self, n: usize, ch: char, attribute: u8) {
        self.cells[n - 1] = Cell { ch, fg: attribute & 15, bg: (attribute >> 4) & 7, original_colour: true };
    }

    pub(crate) fn set_cells(&mut self, cells: &[Cell]) {
        self.cells.copy_from_slice(cells);
    }

    pub fn take_shadow_frames(&mut self) -> Vec<Screen> {
        std::mem::take(&mut self.shadow_frames.0)
    }

    pub fn window(&mut self, x1: u8, y1: u8, x2: u8, y2: u8) {
        self.win = (x1.clamp(1, COLS), y1.clamp(1, ROWS), x2.clamp(x1.clamp(1, COLS), COLS), y2.clamp(y1.clamp(1, ROWS), ROWS));
        self.goto(1, 1);
    }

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

    pub fn background(&mut self, bg: u8) {
        self.bg = bg & 7;
    }

    pub fn clear(&mut self) {
        self.fill(' ');
    }

    pub(crate) fn fill(&mut self, ch: char) {
        let (x1, y1, x2, y2) = self.win;
        for row in y1..=y2 {
            for col in x1..=x2 {
                self.cells[index(col, row)] = Cell { ch, fg: self.fg, bg: self.bg, original_colour: self.original_colour };
            }
        }
        self.goto(1, 1);
    }

    pub fn clear_to_end(&mut self) {
        let (col, row) = self.cursor();
        for c in col..=self.win.2 {
            self.cells[index(c, row)] = Cell { ch: ' ', fg: self.fg, bg: self.bg, original_colour: self.original_colour };
        }
    }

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

    pub fn back(&mut self) {
        self.x = self.x.max(2) - 1;
        let (col, row) = self.cursor();
        self.cells[index(col, row)] = Cell { ch: ' ', fg: self.fg, bg: self.bg, original_colour: self.original_colour };
    }

    pub fn newline(&mut self) {
        self.x = 1;
        self.line_feed();
    }

    pub fn write_at(&mut self, x: u8, y: u8, s: &str) {
        self.goto(x, y);
        self.write(s);
    }

    pub fn window_box(&mut self, x1: u8, y1: u8, x2: u8, y2: u8, title: &str) {
        self.window(1, 2, COLS, ROWS);
        self.colour(self.frame_fg);
        self.background(self.frame_bg);
        self.frame(x1, y1, x2, y2);
        if x2 < 0x4F && y2 < 0x18 {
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
