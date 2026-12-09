use crate::screen::{Cell, Screen, COLS, ROWS};
use crate::text;
use crate::transition;
use app::ports::presenter::{
    magnitude_index, INTRO_BANNER, BET_PROMPT, CASINO_MENU, CASINO_TITLE, REEL_BLANK, REEL_FRAME, SLOT_LOSS, SLOT_TABLE, SLOT_TITLE, SPARKLE, RACETRACK_TITLE, HORSE_NAMES, RACE_BET, RACE_CHOICE, RACE_HORSE, RACE_LAP, RACE_MISHAP, RACE_NEXT_LAP, RACE_ODDS, RACE_PROMPT, RACE_RULE, RACE_TRACK, RACE_WINNER, BANK_TITLE, KEYPAD, PHONE_DASH, PHONE_DOTS, PHONE_TITLE, WRONG_NUMBER, CHART_TICK, COLOR_MUSIC_TITLE, CREDIT_MARK, HINT_LINE, LENT_MARK, MAIN_TITLE, MONEY_MAGNITUDES, SCORES_HEADER, SCORES_TITLE,
    SCORES_UNDERLINE, SCORES_YEAR, NUMBER_PROMPT, ROULETTE_ASK, ROULETTE_CLEAR, ROULETTE_HELP, ROULETTE_TITLE, BLACK, RED,
    CAR_NAMES, MARKET_BAR, MARKET_DOT, MARKET_HEADING, MARKET_HELP, MARKET_ROOMS, MARKET_TITLE, MARKET_UNDERLINE, EXCHANGE_ACRE,
    EXCHANGE_BARREL, EXCHANGE_LAND, EXCHANGE_OIL, EXCHANGE_ROW_LEAD, EXCHANGE_TITLE, EXCHANGE_UNDERLINE,
    PROPERTY_ACRES, PROPERTY_BARRELS, PROPERTY_CAR, PROPERTY_HEADING, PROPERTY_HINT, PROPERTY_HOUSE, PROPERTY_LAND, PROPERTY_OIL,
    PROPERTY_ROOMS, PROPERTY_TITLE, PROPERTY_UNDERLINE, SECRETARY_HEADER, SECRETARY_LAND, SECRETARY_OIL, SECRETARY_RULE, SECRETARY_TITLE, PAUSE_TEXT, PAUSE_TITLE,
    AUTHOR_LINES, ADVERT_CONTACT, ADVERT_LINES, ADVERT_MORE_LINES, ADVERT_MORE_TITLE, ADVERT_TITLE,
};
use app::ports::RandomSource;
use domain::real48::Real48;
use app::ports::{Line, MarketColumn, MarketRow, MessageError, MessageId, Messages, Panel, Param, Piece, RaceLane, ScoreLine, View, MONTH_NAMES};
use domain::casino::is_black;
use domain::money::MoneyText;

#[derive(Default)]
pub struct Canvas {
    pub screen: Screen,
    pub under_box: Option<Screen>,
    pub under_charts: Option<Screen>,
    pub saved: Option<Screen>,
    key_col: u8,
    entry: Option<(u8, u8)>,
    phone_at: Option<u8>,
    note: Option<(u8, Vec<char>, Option<Vec<Cell>>)>,
    pub transition_mode: u8,
    box_title: String,
    pub frames: Vec<Screen>,
    pub pause_random: Option<Box<dyn RandomSource>>,
    pause: Option<Pause>,
    author_under: Option<(u8, Screen)>,
}

struct Pause {
    under: Screen,
    attribute: u8,
    shade: char,
}

const SHADE_CHARS: [char; 2] = ['░', '▒'];
const PAUSE_PASSES: usize = 20;
const PAGE_CELLS: u16 = 2000;

const MARKER_CHARS: [char; 10] = ['\x01', '\x02', '\x03', '\x04', '\x05', '\x06', '\x0B', '\x0C', '\x0F', '$'];

const AUTHOR_WIDTH: u8 = 47;
const AUTHOR_LEFT: u8 = 16;

fn author_cells(bottom: u8) -> impl Iterator<Item = (u8, u8)> {
    (0..=AUTHOR_LINES.len() as u8).filter(move |&j| bottom - j <= ROWS).flat_map(|j| (1..=AUTHOR_WIDTH + 1).map(move |i| (j, i)))
}

const SMALL_BOX: (u8, u8) = (37, 45);

const KEY_NAMES: [(&str, u8); 6] = [("ds_011e", 1), ("ds_0122", 9), ("ds_0126", 18), ("ds_012a", 27), ("ds_012e", 40), ("ds_0132", 54)];

const NOTE_ROW: u8 = 22;

impl Canvas {
    pub fn show(&mut self, view: &View, m: &dyn Messages) -> Result<(), MessageError> {
        if !matches!(view, View::Panel(_) | View::ToggleNote { .. }) {
            self.hide_note();
        }
        match view {
            View::ToggleNote { text } => {
                self.hide_note();
                let text: Vec<char> = printable::glyphs(&format!(" {} ", m.text(*text, &[])?)).chars().take(usize::from(COLS)).collect();
                self.note = Some(((COLS - text.len() as u8) / 2 + 1, text, None));
                self.draw_note();
            }
            View::ToggleNoteEnd => self.note = None,
            View::Text(line) => self.text(line, m)?,
            View::IntroBox { i, title } => {
                let s = &mut self.screen;
                if *i == 1 {
                    s.window(1, 1, 80, 25);
                    s.background(3);
                    s.clear();
                }
                let (fg, bg) = (s.frame_fg, s.frame_bg);
                (s.frame_fg, s.frame_bg) = (i + 1, *i);
                s.window_box(4 * i, i + 1, 80 - 4 * i, 24 - 2 * i, &title.text(m)?);
                (s.frame_fg, s.frame_bg) = (fg, bg);
            }
            View::IntroBanner(i) => {
                let s = &mut self.screen;
                s.window(29, 10, 51, 10);
                s.colour(*i);
                let text: String = m.text(INTRO_BANNER, &[])?.chars().skip(usize::from(15 - i)).take(15).collect();
                s.original_colour = true;
                s.write_at(3, 1, &text);
                s.original_colour = false;
            }
            View::IntroLetter { letter, lit } => {
                if let Some(ch) = m.text(INTRO_BANNER, &[])?.chars().nth(usize::from(letter - 1)) {
                    self.screen.colour(if *lit { (letter - 4) % 6 + 1 } else { 0 });
                    self.screen.original_colour = true;
                    self.screen.write_at(letter + 2, 1, &ch.to_string());
                    self.screen.original_colour = false;
                }
            }
            View::IntroBoxClose(i) => {
                self.screen.window_box(3 * i, i + 1, 80 - 3 * i, 24 - i, "");
                if *i == 1 {
                    self.screen.window(1, 1, 80, 25);
                }
            }
            View::MessageBox { title, text } => self.message_box(&title.text(m)?, &text.box_text(m)?),
            View::MainScreen => self.main_screen(m)?,
            View::MainScreenRestore => {
                if let Some(under) = self.under_charts.take() {
                    self.screen = under;
                }
            }
            View::Panel(p) => self.panel(p, m)?,
            View::SaveScreen => self.saved = Some(self.screen.clone()),
            View::RestoreScreen => {
                self.screen.window(2, 3, 79, 23);
                if let Some(saved) = &self.saved {
                    self.screen.put_cells(saved);
                }
            }
            View::ChartLabel { row, label } => {
                self.screen.write_at(2, *row, label);
                self.screen.write_at(5, *row, &m.text(CHART_TICK, &[])?);
            }
            View::ChartMonths => {
                self.screen.colour(2);
                for (i, id) in (1u8..).zip(MONTH_NAMES) {
                    self.screen.write_at(i * 5 + 1, 17, &m.text(id, &[])?);
                }
                self.screen.colour(14);
            }
            View::ChartBar { month, height } => self.bar(*month, *height),
            View::BankTable { lent, credit } => self.bank_table(lent, credit, m)?,
            View::ColorMusic => self.screen.window_box(30, 12, 50, 20, &m.text(COLOR_MUSIC_TITLE, &[])?),
            View::MusicColours { colour, spots } => {
                let s = &mut self.screen;
                s.background(*colour);
                s.goto(1, *colour);
                s.colour(*colour);
                s.clear_to_end();
                for &(x, y) in spots {
                    s.write_at(x, y, " ");
                }
            }
            View::HighScores { year, rows, highlight } => self.high_scores(*year, rows, *highlight, m)?,
            View::HighScoresClose | View::RestoreScreenCells => {
                if let Some(saved) = &self.saved {
                    self.screen.put_cells(saved);
                }
            }
            View::TextBackground(colour) => self.screen.background(*colour),
            View::Phone { surname, number } => self.phone(*surname, number, m)?,
            View::PhoneKey { digit, lit } => {
                let s = &mut self.screen;
                s.colour(if *lit { 4 } else { 0 });
                let (x, y) = match digit.checked_sub(1) {
                    None => (4, 4),
                    Some(k) => (k % 3 * 2 + 2, k / 3 + 1),
                };
                s.write_at(x, y, &digit.to_string());
            }
            View::PhoneTyped { place, key } => self.phone_typed(*place, *key, m)?,
            View::WrongNumber => {
                let s = &mut self.screen;
                s.window(32, 18, 47, 20);
                s.colour(0x82);
                for (i, id) in WRONG_NUMBER.into_iter().enumerate() {
                    if i > 0 {
                        s.newline();
                    }
                    s.write(&m.text(id, &[])?);
                }
            }
            View::Racetrack { lanes } => self.racetrack(lanes, m)?,
            View::RaceChoice { horse } => {
                let s = &mut self.screen;
                s.write(&m.text(RACE_CHOICE, &[])?);
                s.colour(4);
                s.write(&m.text(*horse, &[])?);
                s.colour(0);
            }
            View::RaceBetPrompt => self.screen.write_at(45, 6, &m.text(RACE_BET, &[])?),
            View::RaceTrack => {
                self.screen.write(&m.text(RACE_TRACK, &[])?);
                self.screen.newline();
            }
            View::RaceMarker { lane, col } => {
                self.screen.colour(lane + 1);
                self.screen.write_at(*col, lane + 8, &m.text(RACE_HORSE, &[])?);
            }
            View::RaceLap { lane, lap } => {
                let s = &mut self.screen;
                for row in [lane + 8, 14] {
                    s.goto(1, row);
                    s.clear_to_end();
                }
                s.write_at(1, 14, &m.text(RACE_LAP, &[])?);
                s.write(&lap.to_string());
            }
            View::RaceNextLap { horse } => {
                let text = m.text(RACE_NEXT_LAP, &[])? + &m.text(*horse, &[])?;
                self.screen.write_at(9, 14, &text);
            }
            View::RaceMishap { horse, mishap } => {
                let text = m.text(RACE_MISHAP, &[])? + &m.text(*horse, &[])? + &m.text(*mishap, &[])?;
                self.screen.write_at(9, 15, &text);
            }
            View::RaceWinner { horse } => {
                let s = &mut self.screen;
                s.goto(1, 14);
                s.clear_to_end();
                s.write_at(1, 14, &(m.text(RACE_WINNER, &[])? + &m.text(*horse, &[])?));
            }
            View::Casino => {
                self.screen.window_box(3, 4, 77, 20, &m.text(CASINO_TITLE, &[])?);
                self.screen.write_at(10, 1, &m.text(CASINO_MENU, &[])?);
            }
            View::CasinoFill => self.screen.fill('▓'),
            View::SlotMachine => self.slot_machine(m)?,
            View::Reels(reels) => self.reels(*reels, m)?,
            View::SpinLamps { lamp, previous, sparkles } => {
                let s = &mut self.screen;
                let glyph = m.text(SPARKLE, &[])?;
                s.colour(12);
                s.write_at(0x37 - lamp, 6, &glyph);
                s.colour(15);
                s.write_at(0x37 - previous, 6, &glyph);
                for (dx, colour) in sparkles {
                    s.goto(dx + 0x30, 2);
                    s.colour(*colour);
                    s.write(&glyph);
                }
            }
            View::BetPrompt => {
                let s = &mut self.screen;
                s.colour(7);
                s.goto(2, 8);
                s.clear_to_end();
                s.write_at(2, 8, &m.text(BET_PROMPT, &[])?);
            }
            View::Balance(line) => {
                let s = &mut self.screen;
                s.goto(2, 10);
                s.clear_to_end();
                s.colour(15);
                s.write_at(2, 10, &line.text(m)?);
            }
            View::SlotLoss => {
                self.screen.colour(0x84);
                self.screen.write_at(0x2D, 8, &m.text(SLOT_LOSS, &[])?);
            }
            View::SlotWin(line) => {
                self.screen.colour(6);
                self.screen.write_at(0x1E, 8, &line.text(m)?);
            }
            View::RouletteBoard => self.roulette_board(m)?,
            View::RouletteCell(n) => self.roulette_cell(*n),
            View::RouletteAsk => {
                let s = &mut self.screen;
                s.write_at(2, 7, &m.text(ROULETTE_CLEAR, &[])?);
                s.write_at(2, 7, &m.text(ROULETTE_ASK, &[])?);
            }
            View::RouletteEcho(id) => self.screen.write(&m.text(*id, &[])?),
            View::RouletteColour { black } => {
                self.screen.colour(if *black { 0 } else { 4 });
                self.screen.write(&m.text(if *black { BLACK } else { RED }, &[])?);
            }
            View::Market { rows } => self.market(rows, m)?,
            View::Exchange { land, oil, land_price, oil_price } => self.exchange(land, oil, *land_price, *oil_price, m)?,
            View::Secretary { reminders, oil, land } => self.secretary(reminders, oil, land, m)?,
            View::Property { house, car, land, oil } => self.property(house, car, land, oil, m)?,
            View::PauseBegin => self.pause_begin(),
            View::Pause { secs } => self.pause_frame(*secs, m)?,
            View::PauseEnd => self.pause_end(),
            View::AuthorBox { bottom } => self.author_box(*bottom, m)?,
            View::AuthorBoxOff => self.author_box_off(),
            View::ToolkitAdvert => self.toolkit_advert(m)?,
            View::ToolkitAdvertMore => self.toolkit_advert_more(m)?,
            View::MarketCell { column, item, lit } => {
                let s = &mut self.screen;
                let (bg, fg) = if *lit { (15, 0) } else { (1, 14) };
                s.background(bg);
                s.colour(fg);
                let wide = u8::from(*item >= 10);
                let (x, id) = match column {
                    MarketColumn::Cars => (4 + wide, CAR_NAMES[usize::from(*item) - 1]),
                    MarketColumn::Houses => (31 + 2 * wide, MARKET_ROOMS),
                };
                s.write_at(x, item + 2, &m.text(id, &[])?);
            }
            View::RouletteNumberPrompt => {
                self.screen.write_at(16, 7, &m.text(NUMBER_PROMPT, &[])?);
                self.screen.goto(23, 7);
            }
            View::LineAgain => {
                if let Some((x, y)) = self.entry {
                    self.screen.goto(x, y);
                    self.screen.clear_to_end();
                }
            }
        }
        if matches!(view, View::RestoreScreen) {
            self.draw_note();
        }
        Ok(())
    }

    fn phone(&mut self, surname: MessageId, number: &[u8; 7], m: &dyn Messages) -> Result<(), MessageError> {
        let d: String = number.iter().map(|n| char::from(b'0' + n)).collect();
        let dash = m.text(PHONE_DASH, &[])?;
        let line = format!("{}{}{}{dash}{}{dash}{}", m.text(surname, &[])?, m.text(PHONE_DOTS, &[])?, &d[..3], &d[3..5], &d[5..]);
        let line: String = line.chars().take(80).collect();
        let len = line.chars().count() as u8;
        let s = &mut self.screen;
        s.window_box(25, 12, len + 27, 22, &m.text(PHONE_TITLE, &[])?);
        s.fill('░');
        s.colour(7);
        s.write(&format!(" {line}"));
        let x = 26 + (len + 1 - 11) / 2;
        self.phone_at = Some(x);
        let s = &mut self.screen;
        s.window_box(x, 14, x + 10, 21, "");
        s.window(x + 2, 18, x + 8, 21);
        s.colour(0);
        for (i, id) in KEYPAD.into_iter().enumerate() {
            if i > 0 {
                s.newline();
            }
            s.write(&m.text(id, &[])?);
        }
        let (fg, bg) = (s.fg, s.bg);
        s.window(1, 1, 80, 25);
        s.colour(8);
        s.background(0);
        s.original_colour = true;
        s.write_at(x + 1, 16, &format!("···{dash}··{dash}··"));
        s.original_colour = false;
        s.colour(fg);
        s.background(bg);
        s.window(x + 2, 18, x + 8, 21);
        Ok(())
    }

    fn phone_typed(&mut self, place: u8, key: char, m: &dyn Messages) -> Result<(), MessageError> {
        let Some(x) = self.phone_at else {
            return Ok(());
        };
        let dash = m.text(PHONE_DASH, &[])?;
        let w = dash.chars().count() as u8;
        let col = x + place + w * (u8::from(place > 3) + u8::from(place > 5));
        let text = if place == 4 || place == 6 { format!("{dash}{key}") } else { key.to_string() };
        let s = &mut self.screen;
        let bg = s.bg;
        s.window(1, 1, 80, 25);
        s.colour(14);
        s.background(0);
        s.write_at(col - w * u8::from(place == 4 || place == 6), 16, &text);
        s.background(bg);
        s.window(x + 2, 18, x + 8, 21);
        s.colour(0);
        Ok(())
    }

    fn hide_note(&mut self) {
        if let Some((left, _, under)) = &mut self.note {
            for (i, c) in (0..).zip(under.take().into_iter().flatten()) {
                self.screen.set_cell(*left + i, NOTE_ROW, c);
            }
        }
    }

    fn draw_note(&mut self) {
        let Some((left, text, under @ None)) = &mut self.note else {
            return;
        };
        *under = Some((0..text.len() as u8).map(|i| self.screen.cell(*left + i, NOTE_ROW)).collect());
        for (i, &ch) in (0..).zip(text.iter()) {
            self.screen.set_cell(*left + i, NOTE_ROW, Cell { ch, fg: 14, bg: 0, original_colour: false });
        }
    }

    fn racetrack(&mut self, lanes: &[RaceLane], m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(3, 5, 77, 21, &m.text(RACETRACK_TITLE, &[])?);
        s.colour(3);
        let label = m.text(RACE_ODDS, &[])?;
        let mut w = 0;
        for id in HORSE_NAMES {
            w = w.max(m.text(id, &[])?.chars().count() + 1);
        }
        for (lane, l) in (1..).zip(lanes) {
            s.write(&format!("{lane}. {:.<w$}{label}{}", m.text(l.horse, &[])?, l.odds));
            s.newline();
        }
        s.write(&m.text(RACE_RULE, &[])?);
        s.newline();
        s.colour(0);
        s.write(&m.text(RACE_PROMPT, &[])?);
        Ok(())
    }

    fn slot_machine(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(8, 6, 72, 18, &m.text(SLOT_TITLE, &[])?);
        for id in SLOT_TABLE {
            s.write(&m.text(id, &[])?);
            s.newline();
        }
        let [top, side, divider, bottom] = REEL_FRAME;
        for (row, id) in (1..).zip([top, side, divider, side, divider, side, bottom]) {
            s.write_at(0x2F, row, &m.text(id, &[])?);
        }
        Ok(())
    }

    fn reels(&mut self, reels: [u8; 3], m: &dyn Messages) -> Result<(), MessageError> {
        let blank = m.text(REEL_BLANK, &[])?;
        let s = &mut self.screen;
        s.background(0);
        for (x, v) in [0x30, 0x32, 0x34].into_iter().zip(reels) {
            s.colour(if v == 8 { 9 } else { v });
            s.write_at(x, 4, &format!("{blank}{}{blank}", MARKER_CHARS[usize::from(v) - 1]));
        }
        s.goto(2, 10);
        s.background(1);
        Ok(())
    }

    fn roulette_board(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        self.screen.window_box(9, 6, 71, 18, &m.text(ROULETTE_TITLE, &[])?);
        for n in 0..36 {
            self.roulette_cell(n);
        }
        let s = &mut self.screen;
        s.background(1);
        s.colour(2);
        s.goto(1, 1);
        for id in ROULETTE_HELP {
            s.write(&m.text(id, &[])?);
            s.newline();
        }
        Ok(())
    }

    fn roulette_cell(&mut self, n: u8) {
        let previous = if n == 0 { 35 } else { n - 1 };
        self.roulette_number(n, if n == 0 { 4 } else { 2 });
        self.roulette_number(previous, 15);
    }

    fn roulette_number(&mut self, n: u8, colour: u8) {
        let s = &mut self.screen;
        s.background(if is_black(n) { 0 } else { 4 });
        s.colour(colour);
        s.write_at(n % 6 * 3 + 44, n / 6 + 1, &format!("{n:3}"));
    }

    pub fn start_entry(&mut self) {
        self.entry = Some(self.screen.where_xy());
        self.screen.clear_to_end();
    }

    pub fn closing_frames(&self) -> Vec<Screen> {
        self.under_box.as_ref().map_or(vec![], |under| {
            let mut small = under.clone();
            small.window_box(SMALL_BOX.0, 14, SMALL_BOX.1, 18, &self.box_title);
            small.take_shadow_frames()
        })
    }

    pub fn close_box(&mut self) {
        if let Some(under) = self.under_box.take() {
            self.screen = under;
        }
    }

    fn message_box(&mut self, title: &str, text: &str) {
        self.under_box = Some(self.screen.clone());
        self.box_title = title.to_string();
        self.screen.window_box(SMALL_BOX.0, 14, SMALL_BOX.1, 18, title);
        let w = title.chars().count().max(text.chars().count()).min(74) as u8;
        let left = (76 - w) / 2 + 1;
        self.screen.window_box(left, 14, left + w + 4, 18, title);
        self.screen.newline();
        self.screen.write(&format!(" {text}"));
    }

    fn text(&mut self, line: &Line, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        let Some(Piece::Msg(id, params)) = line.0.first() else {
            s.write(&line.text(m)?);
            s.newline();
            return Ok(());
        };
        let text = line.text(m)?;
        match id.0 {
            "img_0ab6_205b" => {
                self.frames = transition::frames(s, &transition::picture(&text), self.transition_mode);
                if let Some(last) = self.frames.last() {
                    self.screen = last.clone();
                }
            }
            "str_0ab6_0c4b" => {
                s.window(1, 1, 80, 25);
                s.background(0);
                s.clear();
                s.colour(7);
                s.write_at(2, 1, &text);
            }
            "str_0ab6_0c55" => s.write_at(75, 1, &text),
            "str_0ab6_0c5a" => {
                s.colour(0);
                s.write_at(self.key_col + 10, 25, &text);
            }
            k if KEY_NAMES.iter().any(|(n, _)| *n == k) => {
                self.key_col = KEY_NAMES.iter().find(|(n, _)| *n == k).map_or(1, |(_, c)| *c);
                s.background(15);
                s.colour(4);
                let start = self.key_col + 7;
                let covered = match s.cursor() {
                    (x, 25) if x > start => x - start,
                    _ => 0,
                };
                let name: String = text.chars().skip(usize::from(covered)).collect();
                s.write_at(start + covered, 25, &name);
            }
            k if ["ds_0136", "ds_0141", "ds_014c", "ds_0157", "ds_0162", "ds_016d"].contains(&k) => s.write(&text),
            "str_0ab6_1a6c" => {
                s.window(2, 2, 79, 24);
                s.background(3);
                s.colour(6);
                s.clear();
                s.fill('$');
                s.window(11, 3, 69, 12);
                s.background(0);
                s.colour(7);
                s.clear();
                for (x, y) in [(2, 1), (58, 1), (2, 10), (58, 10)] {
                    s.write_at(x, y, "\t");
                }
                let mut w = text.chars().count();
                for row in ["str_0ab6_1a7a", "str_0ab6_1aa0"] {
                    w += m.text(MessageId(row), &[])?.chars().count();
                }
                s.colour(12);
                s.write_at(1 + (59usize.saturating_sub(w) / 2) as u8, 2, &text);
            }
            "str_0ab6_1a7a" => {
                s.colour(3);
                s.write(&text);
            }
            "str_0ab6_1aa0" => s.write(&text),
            "str_0ab6_1abd" => s.write_at(5, 3, &text),
            "str_0ab6_1af2" => {
                s.colour(15);
                s.write_at(17, 5, &text);
            }
            "str_0ab6_1b0c" => {
                s.colour(9);
                s.write_at(14, 6, &text);
            }
            "str_0ab6_1b1c" => {
                s.colour(14);
                s.write(&text);
            }
            "rmk_credit_remaster" | "rmk_credit_github" => {
                s.colour(3);
                let row = if id.0 == "rmk_credit_remaster" { 8 } else { 9 };
                s.write_at(1 + (59usize.saturating_sub(text.chars().count()) / 2) as u8, row, &text);
            }
            "str_0ab6_1bc2" => {
                s.window_box(15, 12, 65, 18, &text);
                s.colour(3);
            }
            "str_0ab6_1bcb" => s.write(&text),
            "str_0ab6_1bd2" => {
                s.write(&format!("{text:>40}"));
                s.newline();
            }
            "str_0ab6_1bf5" => {
                s.goto(1, 2);
                s.colour(4);
                s.write(&m.text(*id, &[])?);
                s.clear_to_end();
                s.colour(14);
                let typed = match params.first() {
                    Some(Param::Text(t)) => t.as_str(),
                    _ => "",
                };
                s.write_at(17, 2, typed);
            }
            "str_0ab6_1c05" => {
                s.goto(1, 3);
                s.colour(7);
                s.write(&text);
                s.newline();
            }
            "str_0db6_4658" => {
                s.window_box(12, 12, 68, 21, &text);
                s.colour(0);
            }
            "str_0ab6_12e1" => {
                if self.under_charts.is_none() {
                    self.under_charts = Some(s.clone());
                }
                s.window_box(6, 3, 75, 21, &text);
                s.colour(0);
            }
            "str_0ab6_12f4" => {
                let year = line.0.iter().position(|p| matches!(p, Piece::Param(_))).unwrap_or(line.0.len());
                let (field, rest) = line.0.split_at(year);
                s.write(&format!("{:>40}", Line(field.to_vec()).text(m)?));
                s.write(&Line(rest.to_vec()).text(m)?);
                s.newline();
                axes(s);
            }
            "str_0000_1efe" | "str_0000_1f2d" => {
                s.goto(1, 7);
                s.clear_to_end();
                s.write(&text);
            }
            "str_0000_1d2d" => {
                s.goto(1, 8);
                s.clear_to_end();
                s.write(&text);
            }
            "str_0000_1f1e" => s.write(&text),
            "str_0000_32cf" | "str_0000_3374" | "str_0000_4295" | "str_0000_4358" => s.write(&text),
            _ => {
                s.write(&text);
                s.newline();
            }
        }
        Ok(())
    }

    fn main_screen(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        hint_line(s, &m.text(HINT_LINE, &[])?);
        s.window_box(1, 1, 80, 23, &m.text(MAIN_TITLE, &[])?);
        s.fill('▒');
        (s.frame_bg, s.frame_fg, s.frame_style) = (3, 0, 2);
        s.window_box(3, 3, 30, 6, "");
        s.frame_style = 1;
        s.window_box(3, 9, 30, 14, "");
        s.window_box(35, 3, 77, 11, "");
        (s.frame_fg, s.frame_bg) = (2, 1);
        s.window(2, 3, 79, 23);
        Ok(())
    }

    fn panel(&mut self, p: &Panel, m: &dyn Messages) -> Result<(), MessageError> {
        let t = text::panel(p, m)?;
        let s = &mut self.screen;
        s.window(2, 3, 79, 23);
        s.background(3);
        s.colour(0);
        s.write_at(6, 3, &t.date);
        s.colour(p.weekday_colour);
        s.write_at(10, 4, &t.weekday);
        for (row, blank) in (3..).zip(&t.blank_rows) {
            s.write_at(52, row, blank);
        }
        s.colour(0);
        let places = [(37, 3), (37, 4), (37, 5), (37, 6), (36, 7), (37, 8), (37, 9), (4, 9), (4, 10), (4, 11), (4, 12)];
        for ((x, y), line) in places.into_iter().zip(&t.stats) {
            s.write_at(x, y, line);
        }
        s.background(1);
        s.colour(2);
        Ok(())
    }

    fn bar(&mut self, month: u8, height: i32) {
        let s = &mut self.screen;
        let x = (month - 1) * 5 + 6;
        let h = height.clamp(0, 15) as u8;
        s.colour(15);
        for j in 1..=h {
            s.write_at(x, 16 - j, "▒▒▒");
        }
        s.colour(8);
        for j in 1..=h {
            s.write_at(x + 3, 16 - j, "█");
        }
        s.write_at(x + 3, 16 - h, "▄");
    }

    fn market(&mut self, rows: &[MarketRow], m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(15, 17 - rows.len() as u8, 65, 22, &m.text(MARKET_TITLE, &[])?);
        s.clear();
        s.colour(5);
        for id in [MARKET_HEADING, MARKET_UNDERLINE] {
            s.write(&m.text(id, &[])?);
            s.newline();
        }
        s.colour(14);
        for ((k, row), car) in (1..).zip(rows).zip(CAR_NAMES) {
            s.write(&format!("{k}"));
            s.write(&m.text(MARKET_DOT, &[])?);
            s.write(&m.text(car, &[])?);
            s.write("-");
            s.write(&row.car_price);
            s.write(&m.text(MARKET_BAR, &[])?);
            s.write(&format!("{k}"));
            s.write(&m.text(MARKET_ROOMS, &[])?);
            s.write(&row.house_price);
            s.newline();
        }
        s.colour(4);
        s.newline();
        s.write(&m.text(MARKET_HELP, &[])?);
        Ok(())
    }

    fn exchange(&mut self, land: &[i32], oil: &[i32], land_price: i32, oil_price: i32, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(7, 9, 73, 20, &m.text(EXCHANGE_TITLE, &[])?);
        s.clear();
        s.colour(0);
        (1..=12).for_each(|k| s.write(&format!("{k:5}")));
        s.newline();
        s.colour(7);
        for row in [land, oil] {
            s.write(&m.text(EXCHANGE_ROW_LEAD, &[])?);
            row.iter().for_each(|x| s.write(&format!("{x:5}")));
            s.newline();
        }
        s.write(&m.text(EXCHANGE_UNDERLINE, &[])?);
        s.newline();
        s.colour(14);
        for (label, x, unit) in [(EXCHANGE_LAND, land_price, EXCHANGE_ACRE), (EXCHANGE_OIL, oil_price, EXCHANGE_BARREL)] {
            s.write(&m.text(label, &[])?);
            s.write(&format!("{x:5}"));
            s.write(&m.text(unit, &[])?);
            s.newline();
        }
        s.newline();
        Ok(())
    }

    fn property(&mut self, house: &Option<(u8, Param)>, car: &Option<(u8, Param)>, land: &Param, oil: &Param, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(10, 8, 70, 20, &m.text(PROPERTY_TITLE, &[])?);
        let mut items = Vec::new();
        if let Some((rooms, value)) = house {
            items.push((format!("{}{rooms}{}", m.text(PROPERTY_HOUSE, &[])?, m.text(PROPERTY_ROOMS, &[])?), m.param(value)?));
        }
        if let Some((k, value)) = car {
            let name = m.text(CAR_NAMES[usize::from(*k) - 1], &[])?;
            items.push((format!("{}{name}", m.text(PROPERTY_CAR, &[])?), m.param(value)?));
        }
        items.push((m.text(PROPERTY_LAND, &[])?, m.param(land)? + &m.text(PROPERTY_ACRES, &[])?));
        items.push((m.text(PROPERTY_OIL, &[])?, m.param(oil)? + &m.text(PROPERTY_BARRELS, &[])?));
        let split = |a: &str| a.trim_start().split_once(' ').map_or((a.trim_start().to_string(), String::new()), |(n, u)| (n.to_string(), format!(" {u}")));
        let w = items.iter().map(|(_, a)| split(a).0.chars().count()).max().unwrap_or(0).max(6);
        let lines: Vec<String> = items.iter().map(|(name, a)| { let (n, u) = split(a); format!("{:<26}{n:>w$}{u}", name.trim_end()) }).collect();
        let widest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let rule = m.text(PROPERTY_UNDERLINE, &[])?;
        let rule = format!("{rule:_<widest$}");
        let mut rows = vec![m.text(PROPERTY_HEADING, &[])?, rule];
        rows.extend(lines);
        for row in rows {
            s.write(&row);
            s.newline();
        }
        s.colour(5);
        s.newline();
        s.write(&m.text(PROPERTY_HINT, &[])?);
        s.newline();
        Ok(())
    }

    fn secretary(&mut self, reminders: &[Line], oil: &[Param; 3], land: &[Param; 3], m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(8, 9, 72, 22, &m.text(SECRETARY_TITLE, &[])?);
        s.clear();
        s.colour(3);
        for line in reminders {
            s.write(&line.text(m)?);
            s.newline();
        }
        s.write(&m.text(SECRETARY_RULE, &[])?);
        s.newline();
        s.colour(0);
        s.write(&m.text(SECRETARY_HEADER, &[])?);
        s.newline();
        for (name, [bought, sold, result]) in [(SECRETARY_OIL, oil), (SECRETARY_LAND, land)] {
            let (b, d, r) = (m.param(bought)?, m.param(sold)?, m.param(result)?);
            s.write(&format!("{}{b:>14}{d:>14}{r:>15}", m.text(name, &[])?));
            s.newline();
        }
        Ok(())
    }

    fn pause_begin(&mut self) {
        let under = self.screen.clone();
        self.screen.background(0);
        let (attribute, shade) = match self.pause_random.as_deref_mut() {
            Some(r) => (pause_attribute(r), SHADE_CHARS[usize::from(r.random(2))]),
            None => (0, SHADE_CHARS[0]),
        };
        self.pause = Some(Pause { under, attribute, shade });
    }

    fn pause_frame(&mut self, secs: u16, m: &dyn Messages) -> Result<(), MessageError> {
        let Some(pause) = self.pause.as_mut() else { return Ok(()) };
        if let Some(r) = self.pause_random.as_deref_mut() {
            for _ in 0..PAUSE_PASSES {
                let cell = r.random(PAGE_CELLS);
                if r.random_real().cmp(rare()) == core::cmp::Ordering::Less {
                    pause.attribute = pause_attribute(r);
                }
                if r.random_real().cmp(rare()) == core::cmp::Ordering::Less {
                    pause.shade = SHADE_CHARS[usize::from(r.random(2))];
                }
                self.screen.put_cell(usize::from(cell) + 1, pause.shade, pause.attribute);
            }
        }
        let s = &mut self.screen;
        s.colour(15);
        s.write_at(0x1C, 0x0A, &m.text(PAUSE_TITLE, &[])?);
        s.colour(0x8F);
        s.write_at(0x20, 0x0C, &m.text(PAUSE_TEXT, &[])?);
        s.colour(14);
        s.write(&secs.to_string());
        Ok(())
    }

    fn pause_end(&mut self) {
        self.screen.colour(14);
        self.screen.background(1);
        if let Some(pause) = self.pause.take() {
            self.screen.put_cells(&pause.under);
        }
    }

    fn author_box(&mut self, bottom: u8, m: &dyn Messages) -> Result<(), MessageError> {
        let rows = AUTHOR_LINES.len() as u8;
        let mut lines = vec![];
        for id in AUTHOR_LINES {
            let text: Vec<char> = match id {
                Some(id) => m.text(id, &[])?.chars().collect(),
                None => vec![],
            };
            let offset = (usize::from(AUTHOR_WIDTH).saturating_sub(text.len()) / 2) as u8;
            lines.push((offset, text));
        }
        self.author_under = Some((bottom, self.screen.clone()));
        for (j, i) in author_cells(bottom) {
            let (col, row) = (AUTHOR_LEFT - 1 + i, bottom - j);
            let under = self.screen.cell(col, row);
            let cell = if (j == 0 && i != 1) || (i == AUTHOR_WIDTH + 1 && j != rows) {
                Cell { fg: 7, bg: 0, ..under }
            } else if i == AUTHOR_WIDTH + 1 || j == 0 {
                continue;
            } else {
                let (offset, text) = &lines[usize::from(rows - j)];
                let k = (i - 1).checked_sub(*offset);
                let ch = k.and_then(|k| text.get(usize::from(k))).copied().unwrap_or(' ');
                let fg = if ch.is_ascii_digit() { 15 } else { 2 };
                Cell { ch, fg, bg: 1, original_colour: false }
            };
            self.screen.set_cell(col, row, cell);
        }
        Ok(())
    }

    fn author_box_off(&mut self) {
        if let Some((bottom, under)) = self.author_under.take() {
            for (j, i) in author_cells(bottom) {
                let (col, row) = (AUTHOR_LEFT - 1 + i, bottom - j);
                self.screen.set_cell(col, row, under.cell(col, row));
            }
        }
    }

    fn toolkit_advert(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window(1, 1, 80, 25);
        s.background(2);
        s.colour(6);
        s.clear();
        s.fill('▓');
        s.window_box(4, 2, 76, 22, &m.text(ADVERT_TITLE, &[])?);
        for (id, pad) in ADVERT_LINES {
            match id {
                Some(id) => styled_line(s, &m.text(id, &[])?, pad, &OFFER),
                None => s.newline(),
            }
        }
        s.colour(0);
        s.write(&m.text(ADVERT_CONTACT, &[])?);
        Ok(())
    }

    fn toolkit_advert_more(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        (s.frame_bg, s.title_fg) = (3, 4);
        s.window_box(3, 3, 77, 13, &m.text(ADVERT_MORE_TITLE, &[])?);
        for (id, pad) in ADVERT_MORE_LINES {
            styled_line(s, &m.text(id, &[])?, pad, &PROGRAMS);
        }
        Ok(())
    }

    fn bank_table(&mut self, lent: &[String], credit: &[String], m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(5, 10, 75, 20, &m.text(BANK_TITLE, &[])?);
        (1..=6).for_each(|k| s.write(&format!("{k:10}")));
        s.newline();
        for (colour, mark, rows) in [(7, LENT_MARK, lent), (3, CREDIT_MARK, credit)] {
            s.colour(colour);
            for half in rows.chunks(6) {
                s.write(&m.text(mark, &[])?);
                half.iter().for_each(|x| s.write(x));
                s.newline();
            }
        }
        s.write(&m.text(MessageId("str_0000_1ddf"), &[])?);
        s.newline();
        Ok(())
    }
}

impl Canvas {
    fn high_scores(&mut self, year: u16, rows: &[ScoreLine], highlight: Option<u8>, m: &dyn Messages) -> Result<(), MessageError> {
        let title = format!("{}{year:4}{}", m.text(SCORES_TITLE, &[])?, m.text(SCORES_YEAR, &[])?);
        let s = &mut self.screen;
        s.window_box(3, 2, 78, 21, &title);
        s.colour(15);
        s.write(&m.text(SCORES_HEADER, &[])?);
        s.newline();
        s.colour(14);
        s.write(&m.text(SCORES_UNDERLINE, &[])?);
        s.newline();
        for (row, line) in (1..).zip(rows) {
            let lit = highlight == Some(row);
            let plain = |c: u8| if lit { 4 } else { c };
            s.colour(plain(3));
            s.write(&format!("{:>10}", line.name.text(m)?));
            s.colour(plain(2));
            for x in [&line.grobl, &line.land, &line.oil] {
                s.write(&format!("{:>13}", plain_money(x, m)?));
            }
            s.colour(plain(14));
            s.write(&format!("{:>9}", line.time));
            s.colour(plain(7));
            s.write(&format!("{:>9}", line.date));
            s.colour(15);
            s.write(&format!("{:>6}", line.score));
            s.newline();
        }
        Ok(())
    }
}

fn plain_money(x: &MoneyText, m: &dyn Messages) -> Result<String, MessageError> {
    let word = match magnitude_index(x) {
        Some(i) => m.text(MONEY_MAGNITUDES[i], &[])?,
        None => String::new(),
    };
    Ok(format!("{}{word}", x.number()))
}

fn axes(s: &mut Screen) {
    s.colour(15);
    (2..=16).for_each(|y| s.write_at(5, y, "│"));
    (6..=64).for_each(|x| s.write_at(x, 16, "─"));
    s.write_at(5, 16, "└");
    s.write_at(5, 2, "\u{18}");
    s.write_at(65, 16, "\u{1a}");
    (1..=12u8).for_each(|i| s.write_at(i * 5 + 2, 16, "┬"));
}

const HINT_SPAN: (u8, u8) = (20, 60);

fn hint_line(s: &mut Screen, text: &str) {
    let (first, last) = HINT_SPAN;
    let span = usize::from(last - first + 1);
    let text: String = text.chars().take(span).collect();
    let len = text.chars().count();
    s.window(1, 1, 80, 25);
    s.colour(7);
    s.background(0);
    s.write_at(first + ((span - len) / 2) as u8, 1, &text);
}

fn pause_attribute(r: &mut dyn RandomSource) -> u8 {
    let bg = r.random(8) as u8;
    (bg << 4) + r.random(16) as u8
}

fn rare() -> Real48 {
    Real48::from_regs(0x8D78, 0x6E97, 0x0312)
}

struct LineStyle {
    lead: &'static str,
    digit: u8,
    letter: u8,
    other: u8,
}

const OFFER: LineStyle = LineStyle { lead: "   ", digit: 0, letter: 2, other: 14 };
const PROGRAMS: LineStyle = LineStyle { lead: "", digit: 0, letter: 6, other: 0 };

fn styled_line(s: &mut Screen, text: &str, pad: u8, style: &LineStyle) {
    s.write(style.lead);
    s.write(&" ".repeat(usize::from(pad)));
    for ch in text.chars() {
        s.colour(match ch {
            '0'..='9' => style.digit,
            'A'..='z' | '!' => style.letter,
            _ => style.other,
        });
        s.write(&ch.to_string());
    }
    s.newline();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styled_line_colours_each_class_in_both_modes() {
        const LINE: &str = "@Az9!ц-[`{0";
        for (style, lead, want) in [
            (&OFFER, 3, [14, 2, 2, 0, 2, 14, 14, 2, 2, 14, 0]),
            (&PROGRAMS, 0, [0, 6, 6, 0, 6, 0, 0, 6, 6, 0, 0]),
        ] {
            let mut s = Screen::default();
            styled_line(&mut s, LINE, 2, style);
            let cells: Vec<(char, u8)> = (1..=(lead + 13) as u8).map(|col| (s.cell(col, 1).ch, s.cell(col, 1).fg)).collect();
            let text: String = cells.iter().map(|&(ch, _)| ch).collect();
            assert_eq!(text, format!("{}  {LINE}", " ".repeat(lead)), "the lead, the pad of 2, the line");
            let colours: Vec<u8> = cells[lead + 2..].iter().map(|&(_, fg)| fg).collect();
            assert_eq!(colours, want, "lead {lead}");
            assert_eq!(s.cursor(), (1, 2), "WriteLn: the next row");
        }
    }
}
