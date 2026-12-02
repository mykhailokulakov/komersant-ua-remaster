//! Each view model drawn on the `Screen` where and how the original draws it (the geometry as data, `spec/departures.md` Grid
//! size). Positions are the listing's `Window`, `GotoXY`, `WriteAt` and `DrawWindowBox` arguments.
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

/// The screen and what the drawing remembers between views.
#[derive(Default)]
pub struct Canvas {
    pub screen: Screen,
    /// The screen under an open `MessageBox`, put back when its key is read (0DB6:0A56-0A9C).
    pub under_box: Option<Screen>,
    /// The screen under the year end's charts, put back by `View::MainScreenRestore` (`NewYearScreen`, 0AB6:1A3C).
    pub under_charts: Option<Screen>,
    /// The screen buffer DS:2CBA, written by `View::SaveScreen` and read back by `View::RestoreScreen` (tick step 4.8).
    pub saved: Option<Screen>,
    /// The key-bar column of the last key name drawn (`frame_chars[0]`, DS:0178).
    key_col: u8,
    /// The cursor, in window coordinates, when the last line read started: what `ReadInt`, `ReadIntInRange`, `ReadReal` and
    /// `ReadRealInRange` save at their entry (WhereX/WhereY 0DB6:0070, 0DB6:00F7, 0DB6:0243, 0DB6:02E6) and go back to on
    /// `View::LineAgain`. `None` before the first line read.
    entry: Option<(u8, u8)>,
    /// The last «Телефон» window's keypad left edge, for `View::PhoneTyped` (R66).
    phone_at: Option<u8>,
    /// The live toggle note (R67): its first column on `NOTE_ROW`, its characters, and the cells under it while it is drawn.
    note: Option<(u8, Vec<char>, Option<Vec<Cell>>)>,
    /// ScreenTransition's mode for the opening picture, `Random(10) + 1` (0AB6:088B), which the composition root draws
    /// (`spec/departures.md`, Clock seed); any other value draws nothing.
    pub transition_mode: u8,
    /// The open `MessageBox`'s title, for its small box on closing (0DB6:0A5D).
    box_title: String,
    /// The screens of the last transition, one per step, for the terminal to show `Delay(50)` apart (0AB6:0881-0895).
    pub frames: Vec<Screen>,
    /// The pause's own generator, which the composition root hands over (`spec/departures.md`, Pause screen draws: F11 (b));
    /// without one the pause draws its texts and no decoration.
    pub pause_random: Option<Box<dyn RandomSource>>,
    /// While a pause is up: the screen under it and the decoration's current attribute and character.
    pause: Option<Pause>,
    /// While the author box is up: its bottom row and the screen under it (`ShowAuthorCredits`' local copy, `[bp-26Ah]`).
    author_under: Option<(u8, Screen)>,
}

/// The pause's copy of the screen (its stack buffer, 0000:57C8-5800) and its decoration state: the attribute
/// (`[bp-0FA5h]`) and the character (DS:1D0F).
struct Pause {
    under: Screen,
    attribute: u8,
    shade: char,
}

/// `shade_chars` DS:00E4 = B0 B1 DB 00, of which `Random(2)` reaches only the first two (`spec/turn-calendar.md` rule 24.2).
const SHADE_CHARS: [char; 2] = ['░', '▒'];
/// Decoration passes per `View::Pause`. The original's rate is its machine's; the remake shows one frame per 20 ms key slice,
/// and 20 passes a frame (about 1000 a second) covers the screen in a few seconds (coordinator, KOM-246 Q2).
const PAUSE_PASSES: usize = 20;
/// The cells of the whole 80 × 25 page the decoration writes to, `Random(2000) + 1` (0000:5875).
const PAGE_CELLS: u16 = 2000;

/// `marker_chars[1..10]` (DS:034A, `spec/ds-typed-constants.md` table 15): the reel glyphs, CP866 bytes 01 to 06, 0B, 0C, 0F
/// and `$`, drawn as their pictures through `printable::glyphs`.
const MARKER_CHARS: [char; 10] = ['\x01', '\x02', '\x03', '\x04', '\x05', '\x06', '\x0B', '\x0C', '\x0F', '$'];

/// The author box's text width: odd, so it stays centred on the original box's column 39, and wide enough for the 42 columns
/// of `rmk_credit_remaster` with the 2 blanks a side of the original's narrowest-margined row «  тел.  443-01-54  » (R59). The
/// original's 19-column rows land on its columns 30 to 48.
const AUTHOR_WIDTH: u8 = 47;
/// The text's left column, 39 - 23.
const AUTHOR_LEFT: u8 = 16;

/// The author box's (j, i) on screen for bottom row `bottom`: rows `bottom - j` from 1 to 25, columns `AUTHOR_LEFT - 1 + i`, i up
/// to the shadow column (0DB6:588B, 0DB6:03DC).
fn author_cells(bottom: u8) -> impl Iterator<Item = (u8, u8)> {
    (0..=AUTHOR_LINES.len() as u8).filter(move |&j| bottom - j <= ROWS).flat_map(|j| (1..=AUTHOR_WIDTH + 1).map(move |i| (j, i)))
}

/// `CenterMessageBox` with `w = 4`: `left = (76 - 4) div 2 + 1`, `right = left + 4 + 4` (0DB6:08B1).
const SMALL_BOX: (u8, u8) = (37, 45);

/// The F-key bar's columns, `frame_chars[0]` (DS:0178: 1, 9, 18, 27, 40, 54), for the labels of F1, F2, F3, F4, F9 and Esc
/// (` F1` in the original, `  1` in the uk catalogue, R36).
const KEY_NAMES: [(&str, u8); 6] = [("ds_011e", 1), ("ds_0122", 9), ("ds_0126", 18), ("ds_012a", 27), ("ds_012e", 40), ("ds_0132", 54)];

/// The toggle note's screen row (R67): the main screen's background, under the panel and over the key bar.
const NOTE_ROW: u8 = 22;

impl Canvas {
    pub fn show(&mut self, view: &View, m: &dyn Messages) -> Result<(), MessageError> {
        if !matches!(view, View::Panel(_) | View::ToggleNote { .. }) {
            self.hide_note(); // no other drawing sees the note, and no saved screen holds it (R67)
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
                    s.background(3); // orig: 0AB6:08A5-08AD
                    s.clear();
                }
                let (fg, bg) = (s.frame_fg, s.frame_bg);
                (s.frame_fg, s.frame_bg) = (i + 1, *i); // DS:4699 set: TextColor(x1 div 4 + 1), TextBackground(x1 div 4) (0DB6:06A5)
                s.window_box(4 * i, i + 1, 80 - 4 * i, 24 - 2 * i, &title.text(m)?); // orig: 0AB6:08F7-092F
                (s.frame_fg, s.frame_bg) = (fg, bg);
            }
            View::IntroBanner(i) => {
                let s = &mut self.screen;
                s.window(29, 10, 51, 10); // box 7's inside, DrawBox(28, 8, 52, 10)
                s.colour(*i);
                let text: String = m.text(INTRO_BANNER, &[])?.chars().skip(usize::from(15 - i)).take(15).collect();
                s.original_colour = true; // R47: the slide-in and the letters keep the original's colours
                s.write_at(3, 1, &text); // orig: 0AB6:09FD-0A24, Copy(banner, 16 - i, 15)
                s.original_colour = false;
            }
            View::IntroLetter { letter, lit } => {
                // a letter past the end of the translated banner draws nothing
                if let Some(ch) = m.text(INTRO_BANNER, &[])?.chars().nth(usize::from(letter - 1)) {
                    self.screen.colour(if *lit { (letter - 4) % 6 + 1 } else { 0 }); // orig: 0AB6:0A63-0A74, then TextColor(0) after the write
                    self.screen.original_colour = true; // R47
                    self.screen.write_at(letter + 2, 1, &ch.to_string()); // orig: 0AB6:0A79-0A9C, 0AB6:0B93-0BB6
                    self.screen.original_colour = false;
                }
            }
            View::IntroBoxClose(i) => {
                self.screen.window_box(3 * i, i + 1, 80 - 3 * i, 24 - i, ""); // orig: 0AB6:0BEF-0C25
                if *i == 1 {
                    self.screen.window(1, 1, 80, 25); // orig: 0AB6:0C31-0C3D
                }
            }
            View::MessageBox { title, text } => self.message_box(&title.text(m)?, &text.box_text(m)?),
            View::MainScreen => self.main_screen(m)?,
            View::MainScreenRestore => {
                if let Some(under) = self.under_charts.take() {
                    self.screen = under; // orig: 0AB6:1A3C-1A50
                }
            }
            View::Panel(p) => self.panel(p, m)?,
            View::SaveScreen => self.saved = Some(self.screen.clone()), // orig: 0000:198E-19A1
            View::RestoreScreen => {
                self.screen.window(2, 3, 79, 23); // orig: 0000:19AB-19B7
                if let Some(saved) = &self.saved {
                    self.screen.put_cells(saved); // orig: 0000:19BC-19CF
                }
            }
            View::ChartLabel { row, label } => {
                // orig: 0AB6:1651-16D9
                self.screen.write_at(2, *row, label);
                self.screen.write_at(5, *row, &m.text(CHART_TICK, &[])?);
            }
            View::ChartMonths => {
                self.screen.colour(2); // orig: 0AB6:16DC
                for (i, id) in (1u8..).zip(MONTH_NAMES) {
                    self.screen.write_at(i * 5 + 1, 17, &m.text(id, &[])?); // orig: 0AB6:16E4-171B
                }
                self.screen.colour(14); // orig: 0AB6:171B
            }
            View::ChartBar { month, height } => self.bar(*month, *height),
            View::BankTable { lent, credit } => self.bank_table(lent, credit, m)?,
            View::ColorMusic => self.screen.window_box(30, 12, 50, 20, &m.text(COLOR_MUSIC_TITLE, &[])?), // orig: 05D0:03CC-03DD
            View::MusicColours { colour, spots } => {
                let s = &mut self.screen;
                s.background(*colour); // orig: 0DB6:568B-56A1
                s.goto(1, *colour);
                s.colour(*colour);
                s.clear_to_end(); // orig: 0DB6:56F7
                for &(x, y) in spots {
                    s.write_at(x, y, " "); // orig: 0DB6:5717-5751
                }
            }
            View::HighScores { year, rows, highlight } => self.high_scores(*year, rows, *highlight, m)?,
            View::HighScoresClose => {
                if let Some(saved) = &self.saved {
                    self.screen.put_cells(saved); // orig: 0DB6:43CF-43EA, no `Window` call
                }
            }
            View::TextBackground(colour) => self.screen.background(*colour), // orig: 05D0:0B7D
            View::Phone { surname, number } => self.phone(*surname, number, m)?,
            View::PhoneKey { digit, lit } => {
                let s = &mut self.screen;
                s.colour(if *lit { 4 } else { 0 }); // orig: 05D0:4360, 05D0:43E5
                let (x, y) = match digit.checked_sub(1) {
                    None => (4, 4), // orig: 05D0:436A-4386
                    Some(k) => (k % 3 * 2 + 2, k / 3 + 1), // orig: 05D0:4388-43B8
                };
                s.write_at(x, y, &digit.to_string());
            }
            View::PhoneTyped { place, key } => self.phone_typed(*place, *key, m)?,
            View::WrongNumber => {
                let s = &mut self.screen;
                s.window(32, 18, 47, 20); // orig: 05D0:4456-4462
                s.colour(0x82); // TextColor($82), green, blinking (KOM-246, G19)
                for (i, id) in WRONG_NUMBER.into_iter().enumerate() {
                    if i > 0 {
                        s.newline();
                    }
                    s.write(&m.text(id, &[])?); // orig: 05D0:446A-44BE
                }
            }
            View::Racetrack { lanes } => self.racetrack(lanes, m)?,
            View::RaceChoice { horse } => {
                let s = &mut self.screen;
                s.write(&m.text(RACE_CHOICE, &[])?); // orig: 0DB6:24A2-24B4
                s.colour(4); // orig: 0DB6:24BC
                s.write(&m.text(*horse, &[])?); // orig: 0DB6:24C1-24F7
                s.colour(0); // orig: 0DB6:24FF
            }
            View::RaceBetPrompt => self.screen.write_at(45, 6, &m.text(RACE_BET, &[])?), // orig: 0DB6:2504-2510
            View::RaceTrack => {
                self.screen.write(&m.text(RACE_TRACK, &[])?); // orig: 0DB6:2604-2611
                self.screen.newline(); // orig: 0DB6:2616
            }
            View::RaceMarker { lane, col } => {
                self.screen.colour(lane + 1); // orig: 0DB6:2665-266C
                self.screen.write_at(*col, lane + 8, &m.text(RACE_HORSE, &[])?); // orig: 0DB6:2691-26A4
            }
            View::RaceLap { lane, lap } => {
                let s = &mut self.screen;
                for row in [lane + 8, 14] {
                    s.goto(1, row); // orig: 0DB6:279B, 0DB6:27D3
                    s.clear_to_end(); // orig: 0DB6:27A0, 0DB6:27D8
                }
                s.write_at(1, 14, &m.text(RACE_LAP, &[])?); // orig: 0DB6:27DD-27E9
                s.write(&lap.to_string()); // orig: 0DB6:27EC-2804
            }
            View::RaceNextLap { horse } => {
                let text = m.text(RACE_NEXT_LAP, &[])? + &m.text(*horse, &[])?;
                self.screen.write_at(9, 14, &text); // orig: 0DB6:283F-2874
            }
            View::RaceMishap { horse, mishap } => {
                let text = m.text(RACE_MISHAP, &[])? + &m.text(*horse, &[])? + &m.text(*mishap, &[])?;
                self.screen.write_at(9, 15, &text); // orig: 0DB6:28A2-28F2
            }
            View::RaceWinner { horse } => {
                let s = &mut self.screen;
                s.goto(1, 14); // orig: 0DB6:2969
                s.clear_to_end(); // orig: 0DB6:296E
                s.write_at(1, 14, &(m.text(RACE_WINNER, &[])? + &m.text(*horse, &[])?)); // orig: 0DB6:2973-29A8
            }
            View::Casino => {
                self.screen.window_box(3, 4, 77, 20, &m.text(CASINO_TITLE, &[])?); // orig: 0DB6:34DB-34ED
                self.screen.write_at(10, 1, &m.text(CASINO_MENU, &[])?); // orig: 0DB6:34F0-34FC
            }
            // the original writes the character bytes only; after `ClrScr` and the menu the window has one attribute throughout
            View::CasinoFill => self.screen.fill('▓'), // orig: 0DB6:3531-3535
            View::SlotMachine => self.slot_machine(m)?,
            View::Reels(reels) => self.reels(*reels, m)?,
            View::SpinLamps { lamp, previous, sparkles } => {
                let s = &mut self.screen;
                let glyph = m.text(SPARKLE, &[])?;
                s.colour(12); // orig: 0DB6:2B89
                s.write_at(0x37 - lamp, 6, &glyph);
                s.colour(15); // orig: 0DB6:2BAE
                s.write_at(0x37 - previous, 6, &glyph);
                for (dx, colour) in sparkles {
                    s.goto(dx + 0x30, 2); // orig: 0DB6:2BE9
                    s.colour(*colour); // orig: 0DB6:2C05
                    s.write(&glyph); // orig: 0DB6:2C15
                }
            }
            View::BetPrompt => {
                let s = &mut self.screen;
                s.colour(7); // orig: 0DB6:2DD7
                s.goto(2, 8); // orig: 0DB6:2DE2
                s.clear_to_end(); // orig: 0DB6:2DE7
                s.write_at(2, 8, &m.text(BET_PROMPT, &[])?); // orig: 0DB6:2DF8
            }
            View::Balance(line) => {
                let s = &mut self.screen;
                s.goto(2, 10); // orig: 0DB6:2F3E
                s.clear_to_end(); // orig: 0DB6:2F43
                s.colour(15); // orig: 0DB6:2F4B
                s.write_at(2, 10, &line.text(m)?); // orig: 0DB6:2F94
            }
            View::SlotLoss => {
                self.screen.colour(0x84); // TextColor($84), red, blinking (KOM-246, G19)
                self.screen.write_at(0x2D, 8, &m.text(SLOT_LOSS, &[])?); // orig: 0DB6:383D-384E
            }
            View::SlotWin(line) => {
                self.screen.colour(6); // orig: 0DB6:3897
                self.screen.write_at(0x1E, 8, &line.text(m)?); // orig: 0DB6:38A8-38DC
            }
            View::RouletteBoard => self.roulette_board(m)?,
            View::RouletteCell(n) => self.roulette_cell(*n),
            View::RouletteAsk => {
                let s = &mut self.screen;
                s.write_at(2, 7, &m.text(ROULETTE_CLEAR, &[])?); // orig: 0DB6:3B0A-3B16
                s.write_at(2, 7, &m.text(ROULETTE_ASK, &[])?); // orig: 0DB6:3B19-3B25
            }
            View::RouletteEcho(id) => self.screen.write(&m.text(*id, &[])?),
            View::RouletteColour { black } => {
                self.screen.colour(if *black { 0 } else { 4 }); // orig: 0DB6:3B83-3B86, 0DB6:3BAD-3BB0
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
                s.background(bg); // orig: 0000:2B49-2B54, 0000:2C10-2C1B
                s.colour(fg);
                // the fixed columns 4 and 31, also on rows 10 and 11, whose number is one digit wider (F-4)
                let (x, id) = match column {
                    MarketColumn::Cars => (4, CAR_NAMES[usize::from(*item) - 1]), // orig: 0000:2B5F-2B7C, 0000:2C27-2C44
                    MarketColumn::Houses => (31, MARKET_ROOMS), // orig: 0000:2B83-2B90, 0000:2C4B-2C58
                };
                s.write_at(x, item + 2, &m.text(id, &[])?);
            }
            View::RouletteNumberPrompt => {
                self.screen.write_at(16, 7, &m.text(NUMBER_PROMPT, &[])?); // orig: 0DB6:3C8B-3C97
                self.screen.goto(23, 7); // orig: 0DB6:3C9A-3CA0
            }
            // with no line read yet there is no point to go back to, and nothing is drawn
            View::LineAgain => {
                if let Some((x, y)) = self.entry {
                    self.screen.goto(x, y); // orig: 0DB6:025F, 0DB6:008C, 0DB6:0341, 0DB6:012A
                    self.screen.clear_to_end(); // orig: 0DB6:0264, 0DB6:0091, 0DB6:0346, 0DB6:012F
                }
            }
        }
        if matches!(view, View::RestoreScreen) {
            self.draw_note(); // a live note outlasts the daily save and restore (R67)
        }
        Ok(())
    }

    /// E32's «Телефон» window (05D0:4167-430F): the original's `DrawWindow(25, 13, len + 27, 21)` with `len` the length of the
    /// line `surname.........ddd-dd-dd` (at most 80, `Copy(…, 1, 80)`), here two rows taller (R66 addendum) and one row higher,
    /// so it and its shadow stay above the key bar (R66 addendum 3), filled with «░»
    /// where the original fills F0h, «Ё» in CP866 (`FillWindow`, characters only; R41); the line after a blank in colour 7; then
    /// the keypad box, 11 wide where the original's is 9, centred in the window with the odd spare column on the right (R66
    /// addendum 2), its inside: the display row of `View::PhoneTyped`, an empty row and the four key rows in colour 0 (R66).
    fn phone(&mut self, surname: MessageId, number: &[u8; 7], m: &dyn Messages) -> Result<(), MessageError> {
        let d: String = number.iter().map(|n| char::from(b'0' + n)).collect();
        let dash = m.text(PHONE_DASH, &[])?;
        let line = format!("{}{}{}{dash}{}{dash}{}", m.text(surname, &[])?, m.text(PHONE_DOTS, &[])?, &d[..3], &d[3..5], &d[5..]);
        let line: String = line.chars().take(80).collect(); // orig: 05D0:4167-4210
        let len = line.chars().count() as u8; // orig: 05D0:4215-4218
        let s = &mut self.screen;
        s.window_box(25, 12, len + 27, 22, &m.text(PHONE_TITLE, &[])?); // orig: 05D0:421B-4232 (25, 13, len + 27, 21); R66 addenda 1, 3
        s.fill('░'); // orig: 05D0:4237
        s.colour(7);
        s.write(&format!(" {line}")); // orig: 05D0:423F-4269
        let x = 26 + (len + 1 - 11) / 2; // the inside is columns 26 to len + 26; the original's is len div 2 + 22
        self.phone_at = Some(x);
        let s = &mut self.screen;
        s.window_box(x, 14, x + 10, 21, ""); // orig: 05D0:427F-4297 (x, 15, x + 8, 20)
        s.window(x + 2, 18, x + 8, 21);
        s.colour(0);
        for (i, id) in KEYPAD.into_iter().enumerate() {
            if i > 0 {
                s.newline();
            }
            s.write(&m.text(id, &[])?); // orig: 05D0:42A4-430F
        }
        let (fg, bg) = (s.fg, s.bg);
        s.window(1, 1, 80, 25);
        s.colour(8);
        s.background(0);
        s.original_colour = true; // dim, exempt from R33 as R58's cells (R66)
        s.write_at(x + 1, 16, &format!("···{dash}··{dash}··"));
        s.original_colour = false;
        s.colour(fg);
        s.background(bg);
        s.window(x + 2, 18, x + 8, 21);
        Ok(())
    }

    /// A key read for the number (R41, R66): in the display row, in the cell of `place`, in colour 14 on black, the dash before
    /// places 4 and 6 with it; then the keys' window again for `View::PhoneKey`. Without a phone window nothing is drawn.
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

    /// The cells under the toggle note put back, if it is drawn; it stays live (R67).
    fn hide_note(&mut self) {
        if let Some((left, _, under)) = &mut self.note {
            for (i, c) in (0..).zip(under.take().into_iter().flatten()) {
                self.screen.set_cell(*left + i, NOTE_ROW, c);
            }
        }
    }

    /// The live toggle note drawn on `NOTE_ROW` in 14 on 0, the cells under it kept (R67).
    fn draw_note(&mut self) {
        let Some((left, text, under @ None)) = &mut self.note else {
            return;
        };
        *under = Some((0..text.len() as u8).map(|i| self.screen.cell(*left + i, NOTE_ROW)).collect());
        for (i, &ch) in (0..).zip(text.iter()) {
            self.screen.set_cell(*left + i, NOTE_ROW, Cell { ch, fg: 14, bg: 0, original_colour: false });
        }
    }

    /// The racetrack's field (`spec/races.md` RC1, RC2): `DrawWindow(3, 5, 77, 21, «Ипподром»)` and `TextColor(3)`; per lane
    /// `lane`, '. ', the name left-aligned with a dot leader to one past the longest horse name (R43 item 1), the odds label and the
    /// odds, then `WriteLn`; the rule and `WriteLn`; `TextColor(0)` and the prompt, after which the key is read.
    fn racetrack(&mut self, lanes: &[RaceLane], m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(3, 5, 77, 21, &m.text(RACETRACK_TITLE, &[])?); // orig: 0DB6:225B-229D
        s.colour(3); // orig: 0DB6:22A3
        let label = m.text(RACE_ODDS, &[])?;
        let mut w = 0;
        for id in HORSE_NAMES {
            w = w.max(m.text(id, &[])?.chars().count() + 1);
        }
        for (lane, l) in (1..).zip(lanes) {
            s.write(&format!("{lane}. {:.<w$}{label}{}", m.text(l.horse, &[])?, l.odds)); // orig: 0DB6:2394-2409 wrote the name `:14` right-aligned
            s.newline();
        }
        s.write(&m.text(RACE_RULE, &[])?); // orig: 0DB6:2438-2445
        s.newline();
        s.colour(0); // orig: 0DB6:2452
        s.write(&m.text(RACE_PROMPT, &[])?); // orig: 0DB6:245C-2464
        Ok(())
    }

    /// C5: `DrawWindow(8, 6, 72, 18, «Однорукий Джо»)`, the payout table's four rows by `WriteLn` from the window's first row,
    /// then the reel frame by `WriteAt` at column 47, rows 1 to 7 (0DB6:3546-364F).
    fn slot_machine(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(8, 6, 72, 18, &m.text(SLOT_TITLE, &[])?); // orig: 0DB6:3546-3558
        for id in SLOT_TABLE {
            s.write(&m.text(id, &[])?); // orig: 0DB6:3586-35DF
            s.newline();
        }
        let [top, side, divider, bottom] = REEL_FRAME;
        for (row, id) in (1..).zip([top, side, divider, side, divider, side, bottom]) {
            s.write_at(0x2F, row, &m.text(id, &[])?); // orig: 0DB6:35F5-364F
        }
        Ok(())
    }

    /// `DrawReels` (0DB6:2AF9): on background 0, each reel's glyph between two blanks at column 48, 50 or 52 of row 4, in the
    /// reel's value as its colour (8 drawn as 9); then the cursor to (2, 10) and background 1.
    fn reels(&mut self, reels: [u8; 3], m: &dyn Messages) -> Result<(), MessageError> {
        let blank = m.text(REEL_BLANK, &[])?;
        let s = &mut self.screen;
        s.background(0); // orig: 0DB6:2B06
        for (x, v) in [0x30, 0x32, 0x34].into_iter().zip(reels) {
            s.colour(if v == 8 { 9 } else { v }); // orig: 0DB6:2A9A-2AAD
            s.write_at(x, 4, &format!("{blank}{}{blank}", MARKER_CHARS[usize::from(v) - 1])); // orig: 0DB6:2AF0
        }
        s.goto(2, 10); // orig: 0DB6:2B3E
        s.background(1); // orig: 0DB6:2B46
        Ok(())
    }

    /// C10: `DrawWindow(9, 6, 71, 18, «Рулетка»)`, `DrawRouletteCell(n)` for n = 0 to 35, so every cell ends in colour 15 but
    /// the ball's, 35; then on background 1 in colour 2 the help lines and the separator by `WriteLn` from (1, 1) (0DB6:3A10-3AE5).
    fn roulette_board(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        self.screen.window_box(9, 6, 71, 18, &m.text(ROULETTE_TITLE, &[])?); // orig: 0DB6:3A10-3A22
        for n in 0..36 {
            self.roulette_cell(n); // orig: 0DB6:3A2C-3A3D
        }
        let s = &mut self.screen;
        s.background(1); // orig: 0DB6:3A3F-3A42
        s.colour(2); // orig: 0DB6:3A47-3A4A
        s.goto(1, 1); // orig: 0DB6:3A53-3A59
        for id in ROULETTE_HELP {
            s.write(&m.text(id, &[])?); // orig: 0DB6:3A5E-3AE5
            s.newline();
        }
        Ok(())
    }

    /// `DrawRouletteCell(n)` (0DB6:2CB8): cell `n` in colour 2 (4 for 0), then the cell before it (35 before 0) in colour 15;
    /// each on background 0 if its number is black (set 0DB6:2C98), else 4.
    fn roulette_cell(&mut self, n: u8) {
        let previous = if n == 0 { 35 } else { n - 1 }; // orig: 0DB6:2CE8-2CFA
        self.roulette_number(n, if n == 0 { 4 } else { 2 }); // orig: 0DB6:2CC6-2D1A
        self.roulette_number(previous, 15); // orig: 0DB6:2D1D-2D4C
    }

    /// `PrintRouletteNumber(n)` (0DB6:2C30) in `colour`: `n:3` at column `(n mod 6) * 3 + 44`, row `n div 6 + 1`.
    fn roulette_number(&mut self, n: u8, colour: u8) {
        let s = &mut self.screen;
        s.background(if is_black(n) { 0 } else { 4 });
        s.colour(colour);
        s.write_at(n % 6 * 3 + 44, n / 6 + 1, &format!("{n:3}"));
    }

    /// A line read starts here: the cursor is saved for `View::LineAgain` (WhereX/WhereY 0DB6:0070, 0DB6:00F7, 0DB6:0243,
    /// 0DB6:02E6), and the rest of the row is cleared, on the first pass as on a retry.
    pub fn start_entry(&mut self) {
        self.entry = Some(self.screen.where_xy());
        self.screen.clear_to_end(); // orig: 0DB6:0091, 0DB6:0264
    }

    /// On the open box's key: the screen comes back, `CenterMessageBox` with `w = 4` draws the small box over it (0DB6:0A56-0A5D);
    /// the screens to show during its shadow `Delay(50)`. Empty when no box is open.
    pub fn closing_frames(&self) -> Vec<Screen> {
        self.under_box.as_ref().map_or(vec![], |under| {
            let mut small = under.clone();
            small.window_box(SMALL_BOX.0, 14, SMALL_BOX.1, 18, &self.box_title);
            small.take_shadow_frames()
        })
    }

    /// The key was read: the box's screen comes back (0DB6:0A9C).
    pub fn close_box(&mut self) {
        if let Some(under) = self.under_box.take() {
            self.screen = under;
        }
    }

    /// `MessageBox` (0DB6:0909): the screen is kept, `CenterMessageBox` draws `DrawWindowBox(left, 14, left + w + 4, 18, title)`
    /// with `left := (76 - w) div 2 + 1` and `w` the longer of the two texts (0DB6:08B1); then `WriteLn; Write(' ' + text)`.
    fn message_box(&mut self, title: &str, text: &str) {
        self.under_box = Some(self.screen.clone());
        self.box_title = title.to_string();
        self.screen.window_box(SMALL_BOX.0, 14, SMALL_BOX.1, 18, title); // orig: 0DB6:09A4-09AB, w = 4
        let w = title.chars().count().max(text.chars().count()).min(74) as u8;
        let left = (76 - w) / 2 + 1;
        self.screen.window_box(left, 14, left + w + 4, 18, title);
        self.screen.newline();
        self.screen.write(&format!(" {text}"));
    }

    fn text(&mut self, line: &Line, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        let Some(Piece::Msg(id, params)) = line.0.first() else {
            // a line that starts with a name, the greeting «<name>   Приступайте к работе» (0AB6:2005-203E), or with a bare parameter
            s.write(&line.text(m)?);
            s.newline();
            return Ok(());
        };
        let text = line.text(m)?;
        match id.0 {
            // the opening picture by ScreenTransition (rule 2); its row 1 is this catalogue text
            "img_0ab6_205b" => {
                self.frames = transition::frames(s, &transition::picture(&text), self.transition_mode);
                if let Some(last) = self.frames.last() {
                    self.screen = last.clone();
                }
            }
            // DrawCreditsAndKeyBar (0AB6:0C5C)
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
                s.write_at(self.key_col + 10, 25, &text); // orig: 0AB6:0D12
            }
            k if KEY_NAMES.iter().any(|(n, _)| *n == k) => {
                self.key_col = KEY_NAMES.iter().find(|(n, _)| *n == k).map_or(1, |(_, c)| *c);
                s.background(15);
                s.colour(4);
                s.write_at(self.key_col + 7, 25, &text); // orig: 0AB6:0CB0-0CE5
            }
            k if ["ds_0136", "ds_0141", "ds_014c", "ds_0157", "ds_0162", "ds_016d"].contains(&k) => s.write(&text),
            // the notice (rule 8, 0AB6:1C49-1D86)
            "str_0ab6_1a6c" => {
                s.window(2, 2, 79, 24);
                s.background(3);
                s.colour(6);
                s.clear();
                s.fill('$'); // intro_draw($24), FillWindowChars (0AB6:1C6F-1C72, 0AB6:0000)
                s.window(11, 3, 69, 12); // two rows taller than the original's (11, 3, 69, 10) for the credit (R51)
                s.background(0);
                s.colour(7);
                s.clear();
                for (x, y) in [(2, 1), (58, 1), (2, 10), (58, 10)] {
                    s.write_at(x, y, "\t");
                }
                // the sentence on one row, centred in the 59 columns, the rows below one up (R43 item 2, `spec/departures.md`)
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
            // the remaster credit (R46, R51, `spec/departures.md`): centred, a blank row before and after it, in the box's cyan
            "rmk_credit_remaster" | "rmk_credit_github" => {
                s.colour(3);
                let row = if id.0 == "rmk_credit_remaster" { 8 } else { 9 };
                s.write_at(1 + (59usize.saturating_sub(text.chars().count()) / 2) as u8, row, &text);
            }
            // registration (rule 11, 0AB6:1E61-203E)
            "str_0ab6_1bc2" => {
                s.window_box(15, 12, 65, 18, &text); // the original's (15, 10, 65, 16), two rows down under the taller notice (R51)
                s.colour(3);
            }
            "str_0ab6_1bcb" => s.write(&text),
            "str_0ab6_1bd2" => {
                s.write(&text);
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
                s.write_at(17, 2, typed); // orig: 0AB6:1F30
            }
            "str_0ab6_1c05" => {
                s.goto(1, 3);
                s.colour(7);
                s.write(&text);
                s.newline();
            }
            // the bankruptcy sale (rules 3 to 10)
            "str_0db6_4658" => {
                s.window_box(12, 12, 68, 21, &text); // orig: 0DB6:4871
                s.colour(0); // orig: 0DB6:4886
            }
            // the price chart (0AB6:1327)
            "str_0ab6_12e1" => {
                if self.under_charts.is_none() {
                    self.under_charts = Some(s.clone());
                }
                s.window_box(6, 3, 75, 21, &text); // orig: 0AB6:135D-136E
                s.colour(0);
            }
            "str_0ab6_12f4" => {
                // `Write(s:40)`: «Зміна цін на » + name + « у » right-aligned in 40 columns, then the year and « році.» (0AB6:137B-13DE)
                let year = line.0.iter().position(|p| matches!(p, Piece::Param(_))).unwrap_or(line.0.len());
                let (field, rest) = line.0.split_at(year);
                s.write(&format!("{:>40}", Line(field.to_vec()).text(m)?));
                s.write(&Line(rest.to_vec()).text(m)?);
                s.newline();
                axes(s);
            }
            // the bank's prompts (rules 6, 8, 11)
            "str_0000_1efe" | "str_0000_1f2d" => {
                s.goto(1, 7); // orig: 0000:239A-23A5, 0000:262A-2635
                s.clear_to_end();
                s.write(&text);
            }
            "str_0000_1d2d" => {
                s.goto(1, 8); // orig: 0000:1D55-1D60
                s.clear_to_end();
                s.write(&text);
            }
            "str_0000_1f1e" => s.write(&text),
            // the amount prompts, `WriteString` and `WriteEnd` with no newline, so the amount is typed on their row (KOM-335)
            "str_0000_32cf" | "str_0000_3374" | "str_0000_4295" | "str_0000_4358" => s.write(&text), // orig: 0000:37FA, 0000:3C89, 0000:48C4, 0000:4CD8
            _ => {
                s.write(&text);
                s.newline();
            }
        }
        Ok(())
    }

    /// The remake's hint line (R42, R44), then `DrawMainScreen` (0000:1A62) and the main loop's colours and window (0000:5B36-5B4C).
    fn main_screen(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        hint_line(s, &m.text(HINT_LINE, &[])?);
        s.window_box(1, 1, 80, 23, &m.text(MAIN_TITLE, &[])?);
        s.fill('▒'); // FillWindow(177)
        (s.frame_bg, s.frame_fg, s.frame_style) = (3, 0, 2); // orig: 0000:1A8A-1A94
        s.window_box(3, 3, 30, 6, "");
        s.frame_style = 1; // orig: 0000:1AAF
        s.window_box(3, 9, 30, 14, "");
        s.window_box(35, 3, 77, 11, "");
        (s.frame_fg, s.frame_bg) = (2, 1); // orig: 0000:5B36-5B3B
        s.window(2, 3, 79, 23);
        Ok(())
    }

    /// The panel (0000:163C-1974) in the main window `Window(2, 3, 79, 23)`.
    fn panel(&mut self, p: &Panel, m: &dyn Messages) -> Result<(), MessageError> {
        let t = text::panel(p, m)?;
        let s = &mut self.screen;
        s.window(2, 3, 79, 23);
        s.background(3);
        s.colour(0);
        s.write_at(6, 3, &t.date); // orig: 0000:163C-16B4
        s.colour(p.weekday_colour);
        s.write_at(10, 4, &t.weekday); // orig: 0000:16D7-16EF
        for (row, blank) in (3..).zip(&t.blank_rows) {
            s.write_at(52, row, blank); // orig: 0000:170E-171A
        }
        s.colour(0);
        // PrintStatLine rows 3 to 6 and the underline at column 36 (bank.md rule 21), then the fee and rate lines
        let places = [(37, 3), (37, 4), (37, 5), (37, 6), (36, 7), (37, 8), (37, 9), (4, 9), (4, 10), (4, 11), (4, 12)];
        for ((x, y), line) in places.into_iter().zip(&t.stats) {
            s.write_at(x, y, line);
        }
        s.background(1);
        s.colour(2); // orig: 0000:1969-1974
        Ok(())
    }

    /// One bar (0AB6:1782-18BB): the face `▒▒▒` in colour 15, the side `█` in colour 8, the top `▄`.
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

    /// `MarketBuyCarOrHouse`'s window and list (0000:299B-2B28): `DrawWindow(15, 17 - catalogue_size, 65, 22, «Рынок»)`, the
    /// heading and underline in colour 5, the rows in 14, `Write(k:0)` so rows 10 and 11 are one column wider, then a blank row
    /// and the help line in colour 4.
    fn market(&mut self, rows: &[MarketRow], m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(15, 17 - rows.len() as u8, 65, 22, &m.text(MARKET_TITLE, &[])?); // orig: 0000:299B-29BE
        s.clear(); // orig: 0000:29BE
        s.colour(5); // orig: 0000:29C3
        for id in [MARKET_HEADING, MARKET_UNDERLINE] {
            s.write(&m.text(id, &[])?); // orig: 0000:29CB-29FE
            s.newline();
        }
        s.colour(14); // orig: 0000:2A03
        for ((k, row), car) in (1..).zip(rows).zip(CAR_NAMES) {
            s.write(&format!("{k}")); // orig: 0000:2A24-2A35
            s.write(&m.text(MARKET_DOT, &[])?);
            s.write(&m.text(car, &[])?);
            s.write("-"); // orig: 0000:2A61-2A67
            s.write(&row.car_price);
            s.write(&m.text(MARKET_BAR, &[])?);
            s.write(&format!("{k}")); // orig: 0000:2AA0-2AAC
            s.write(&m.text(MARKET_ROOMS, &[])?);
            s.write(&row.house_price);
            s.newline(); // orig: 0000:2AE5
        }
        s.colour(4); // orig: 0000:2AFA
        s.newline(); // orig: 0000:2B07
        s.write(&m.text(MARKET_HELP, &[])?); // orig: 0000:2B11-2B23
        Ok(())
    }

    /// `ExchangeBuy`'s window and table (0000:33B1-35D5): `DrawWindow(7, 9, 73, 20, «Біржа»)`, the month numbers 1 to 12 in colour 0,
    /// the two price rows in 7, the underline, the land and oil lines in 14, each number `Write(x:5)`, then a blank row.
    fn exchange(&mut self, land: &[i32], oil: &[i32], land_price: i32, oil_price: i32, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(7, 9, 73, 20, &m.text(EXCHANGE_TITLE, &[])?); // orig: 0000:33B1-33C2
        s.clear(); // orig: 0000:33C7
        s.colour(0); // orig: 0000:33CC
        (1..=12).for_each(|k| s.write(&format!("{k:5}"))); // orig: 0000:33D4-3405
        s.newline();
        s.colour(7); // orig: 0000:3416
        for row in [land, oil] {
            s.write(&m.text(EXCHANGE_ROW_LEAD, &[])?); // orig: 0000:341E-3435, 0000:34A1-34B8
            row.iter().for_each(|x| s.write(&format!("{x:5}"))); // orig: 0000:343A-3490, 0000:34BD-3513
            s.newline();
        }
        s.write(&m.text(EXCHANGE_UNDERLINE, &[])?); // orig: 0000:3524-3536
        s.newline();
        s.colour(14); // orig: 0000:3540
        for (label, x, unit) in [(EXCHANGE_LAND, land_price, EXCHANGE_ACRE), (EXCHANGE_OIL, oil_price, EXCHANGE_BARREL)] {
            s.write(&m.text(label, &[])?); // orig: 0000:3548-3582, 0000:358C-35C6
            s.write(&format!("{x:5}"));
            s.write(&m.text(unit, &[])?);
            s.newline();
        }
        s.newline(); // orig: 0000:35D5
        Ok(())
    }

    /// The property screen's window (0000:43A8-460A): `DrawWindow(10, 8, 70, 20, «Ваша Власність»)`, the heading, its rule line
    /// and the rows in the colour the window leaves, then colour 5, a blank row and the hint. Every row's name is padded to one
    /// 26-column field, so the amounts end on one column and land and oil have no dash (R70, a departure; KOM-338).
    fn property(&mut self, house: &Option<(u8, Param)>, car: &Option<(u8, Param)>, land: &Param, oil: &Param, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(10, 8, 70, 20, &m.text(PROPERTY_TITLE, &[])?); // orig: 0000:43A8-43BE
        let mut items = Vec::new(); // (name, amount and unit)
        if let Some((rooms, value)) = house {
            items.push((format!("{}{rooms}{}", m.text(PROPERTY_HOUSE, &[])?, m.text(PROPERTY_ROOMS, &[])?), m.param(value)?)); // orig: 0000:4424-448B
        }
        if let Some((k, value)) = car {
            let name = m.text(CAR_NAMES[usize::from(*k) - 1], &[])?;
            items.push((format!("{}{name}", m.text(PROPERTY_CAR, &[])?), m.param(value)?)); // orig: 0000:44B9-4519
        }
        items.push((m.text(PROPERTY_LAND, &[])?, m.param(land)? + &m.text(PROPERTY_ACRES, &[])?)); // orig: 0000:451E-4578
        items.push((m.text(PROPERTY_OIL, &[])?, m.param(oil)? + &m.text(PROPERTY_BARRELS, &[])?)); // orig: 0000:457D-45D7
        // The number column is as wide as the widest amount, at least the original's 6, so every amount ends on one column (R70).
        let split = |a: &str| a.trim_start().split_once(' ').map_or((a.trim_start().to_string(), String::new()), |(n, u)| (n.to_string(), format!(" {u}")));
        let w = items.iter().map(|(_, a)| split(a).0.chars().count()).max().unwrap_or(0).max(6);
        let lines: Vec<String> = items.iter().map(|(name, a)| { let (n, u) = split(a); format!("{name:<26}{n:>w$}{u}") }).collect();
        let widest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let rule = m.text(PROPERTY_UNDERLINE, &[])?;
        let rule = format!("{rule:_<widest$}"); // longer only when a row would overtake it
        let mut rows = vec![m.text(PROPERTY_HEADING, &[])?, rule]; // orig: 0000:43C3-43F6
        rows.extend(lines);
        for row in rows {
            s.write(&row);
            s.newline();
        }
        s.colour(5); // orig: 0000:45DC-45DF
        s.newline(); // orig: 0000:45E9
        s.write(&m.text(PROPERTY_HINT, &[])?); // orig: 0000:45F3-4605
        s.newline();
        Ok(())
    }

    /// `SecretaryReport`'s window (`spec/turn-calendar.md` rule 28), three rows taller than the original's `(8, 9, 72, 19)`, so
    /// its 12 rows hold the longest report and its last `WriteLn` with no scroll (R57, `spec/departures.md`).
    fn secretary(&mut self, reminders: &[Line], oil: &[Param; 3], land: &[Param; 3], m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window_box(8, 9, 72, 22, &m.text(SECRETARY_TITLE, &[])?); // y2 19 in the original (0000:52A3-52B4), R57
        s.clear(); // orig: 0000:52B9
        s.colour(3); // orig: 0000:52BE-52C1
        for line in reminders {
            s.write(&line.text(m)?);
            s.newline();
        }
        s.write(&m.text(SECRETARY_RULE, &[])?); // orig: 0000:5598-55AF
        s.newline();
        s.colour(0); // orig: 0000:55B4
        s.write(&m.text(SECRETARY_HEADER, &[])?); // orig: 0000:55BC-55D3
        s.newline();
        for (name, [bought, sold, result]) in [(SECRETARY_OIL, oil), (SECRETARY_LAND, land)] {
            let (b, d, r) = (m.param(bought)?, m.param(sold)?, m.param(result)?);
            s.write(&format!("{}{b:>14}{d:>14}{r:>15}", m.text(name, &[])?)); // orig: 0000:55D8-5737
            s.newline();
        }
        Ok(())
    }

    /// Rule 24.1, 24.2: the pause's copy of the screen, background 0, the first attribute `Random(8) shl 4 + Random(16)` and
    /// character `shade_chars[Random(2)]`, in that order.
    fn pause_begin(&mut self) {
        let under = self.screen.clone(); // orig: 0000:57C8-5800
        self.screen.background(0); // orig: 0000:5805-5808
        let (attribute, shade) = match self.pause_random.as_deref_mut() {
            Some(r) => (pause_attribute(r), SHADE_CHARS[usize::from(r.random(2))]), // orig: 0000:5818-5846
            None => (0, SHADE_CHARS[0]),
        };
        self.pause = Some(Pause { under, attribute, shade });
    }

    /// Rule 24.3: `PAUSE_PASSES` passes of the decoration, then the two texts and the seconds, written in the main loop's window.
    fn pause_frame(&mut self, secs: u16, m: &dyn Messages) -> Result<(), MessageError> {
        let Some(pause) = self.pause.as_mut() else { return Ok(()) };
        if let Some(r) = self.pause_random.as_deref_mut() {
            for _ in 0..PAUSE_PASSES {
                let cell = r.random(PAGE_CELLS); // `Random(2000) + 1`, cell `cell*2-2`, orig: 0000:5875-587E
                if r.random_real().cmp(rare()) == core::cmp::Ordering::Less {
                    pause.attribute = pause_attribute(r); // orig: 0000:5883-58B3
                }
                if r.random_real().cmp(rare()) == core::cmp::Ordering::Less {
                    pause.shade = SHADE_CHARS[usize::from(r.random(2))]; // orig: 0000:58B7-58DB
                }
                self.screen.put_cell(usize::from(cell) + 1, pause.shade, pause.attribute); // orig: 0000:58DE-5940
            }
        }
        let s = &mut self.screen;
        s.colour(15); // orig: 0000:5943-5946
        s.write_at(0x1C, 0x0A, &m.text(PAUSE_TITLE, &[])?); // orig: 0000:594B-5956
        s.colour(0x8F); // blinking white, shown (coordinator, KOM-246 Q3), orig: 0000:595B-595E
        s.write_at(0x20, 0x0C, &m.text(PAUSE_TEXT, &[])?); // orig: 0000:5963-596E
        s.colour(14); // orig: 0000:5973-5976
        s.write(&secs.to_string()); // `Write(secs)`, orig: 0000:597B-5995
        Ok(())
    }

    /// Rule 24.4: colours 14 on 1, and the pause's copy put back (the cells only; the window stays).
    fn pause_end(&mut self) {
        self.screen.colour(14); // orig: 0000:59C3-59C6
        self.screen.background(1); // orig: 0000:59CB-59CE
        if let Some(pause) = self.pause.take() {
            self.screen.put_cells(&pause.under); // orig: 0000:59D3-5A10
        }
    }

    /// `spec/intro-credits.md` rule 15, one step drawn: cell (`29 + i`, `bottom - j`) for i = 1..20, j = 0..4, rows up to 25
    /// only (0DB6:588B). Row j = 0 but column 30, and column 49 but row j = 4, are shadow; the rest is `lines[5 - j][i]`.
    fn author_box(&mut self, bottom: u8, m: &dyn Messages) -> Result<(), MessageError> {
        let rows = AUTHOR_LINES.len() as u8;
        let mut lines = vec![];
        for id in AUTHOR_LINES {
            let text: Vec<char> = match id {
                Some(id) => m.text(id, &[])?.chars().collect(),
                None => vec![],
            };
            let offset = (usize::from(AUTHOR_WIDTH).saturating_sub(text.len()) / 2) as u8; // centred, as the start notice's credit
            lines.push((offset, text));
        }
        self.author_under = Some((bottom, self.screen.clone())); // orig: 0DB6:58B8-58D2
        for (j, i) in author_cells(bottom) {
            let (col, row) = (AUTHOR_LEFT - 1 + i, bottom - j);
            let under = self.screen.cell(col, row);
            let cell = if (j == 0 && i != 1) || (i == AUTHOR_WIDTH + 1 && j != rows) {
                Cell { fg: 7, bg: 0, ..under } // the shadow: attribute 07h, the character kept, orig: 0DB6:58D6-5913
            } else if i == AUTHOR_WIDTH + 1 || j == 0 {
                continue; // orig: 0DB6:591B-592A
            } else {
                let (offset, text) = &lines[usize::from(rows - j)];
                let k = (i - 1).checked_sub(*offset);
                let ch = k.and_then(|k| text.get(usize::from(k))).copied().unwrap_or(' '); // orig: 0DB6:592D-597A
                let fg = if ch.is_ascii_digit() { 15 } else { 2 }; // `set_578e`, 1Fh or 12h, orig: 0DB6:597E-59C7
                Cell { ch, fg, bg: 1, original_colour: false }
            };
            self.screen.set_cell(col, row, cell);
        }
        Ok(())
    }

    /// The cells the last author box step drew over put back, rows up to 25 only (0DB6:59F3-5A58).
    fn author_box_off(&mut self) {
        if let Some((bottom, under)) = self.author_under.take() {
            for (j, i) in author_cells(bottom) {
                let (col, row) = (AUTHOR_LEFT - 1 + i, bottom - j);
                self.screen.set_cell(col, row, under.cell(col, row));
            }
        }
    }

    /// `ShowToolkitAdvert`'s first screen (0DB6:61D6-630D, `spec/intro-credits.md` rule 18).
    fn toolkit_advert(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        s.window(1, 1, 80, 25); // orig: 0DB6:61DB-61E7
        s.background(2); // orig: 0DB6:61EC-61EF
        s.colour(6); // orig: 0DB6:61F4-61F7
        s.clear(); // orig: 0DB6:61FC
        s.fill('▓'); // `FillWindow($B2)`, the character bytes only, orig: 0DB6:6201-6205
        s.window_box(4, 2, 76, 22, &m.text(ADVERT_TITLE, &[])?); // orig: 0DB6:6208-621A
        for (id, pad) in ADVERT_LINES {
            match id {
                Some(id) => styled_line(s, &m.text(id, &[])?, pad, &OFFER),
                None => s.newline(), // orig: 0DB6:62DD-62E2
            }
        }
        s.colour(0); // orig: 0DB6:62F8-62FB
        s.write(&m.text(ADVERT_CONTACT, &[])?); // no `WriteLn`, orig: 0DB6:6300-630D
        Ok(())
    }

    /// `ShowToolkitAdvert`'s second screen (0DB6:6323-63A4). The original's window (3, 3, 77, 12) has 8 rows inside for 8 lines,
    /// each ending in `WriteLn`, so the last one scrolled «ПРОГРАМИ:» out; it ends one row lower here (R63, `spec/departures.md`).
    fn toolkit_advert_more(&mut self, m: &dyn Messages) -> Result<(), MessageError> {
        let s = &mut self.screen;
        (s.frame_bg, s.title_fg) = (3, 4); // orig: 0DB6:6328-632D
        s.window_box(3, 3, 77, 13, &m.text(ADVERT_MORE_TITLE, &[])?); // orig: 0DB6:6332-6344
        for (id, pad) in ADVERT_MORE_LINES {
            styled_line(s, &m.text(id, &[])?, pad, &PROGRAMS);
        }
        Ok(())
    }

    /// `BankVisit`'s window and table (0000:1F5A-21DD).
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
    /// `ShowHighScores`' window and table (0DB6:40F7-4325): each field is written right-aligned in its width; the highlighted
    /// row is colour 4 from the name to the date (rule 18).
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
            s.write(&format!("{:>10}", line.name)); // orig: 0DB6:41E7-41FA
            s.colour(plain(2));
            for x in [&line.grobl, &line.land, &line.oil] {
                s.write(&format!("{:>13}", plain_money(x, m)?)); // orig: 0DB6:4230, 4255, 427A
            }
            s.colour(plain(14));
            s.write(&format!("{:>9}", line.time)); // orig: 0DB6:42B5
            s.colour(plain(7));
            s.write(&format!("{:>9}", line.date)); // orig: 0DB6:42CB-42F0
            s.colour(15);
            s.write(&format!("{:>6}", line.score)); // orig: 0DB6:42FA-4320
            s.newline();
        }
        Ok(())
    }
}

/// `FormatMoney(x, 0)`'s text: the number, then « млн», « млрд» or « трлн»; no money word (`bank.md` rule 24).
fn plain_money(x: &MoneyText, m: &dyn Messages) -> Result<String, MessageError> {
    let word = match magnitude_index(x) {
        Some(i) => m.text(MONEY_MAGNITUDES[i], &[])?,
        None => String::new(),
    };
    Ok(format!("{}{word}", x.number()))
}

/// The chart's axes (0AB6:15A6-164F), in the chart window.
fn axes(s: &mut Screen) {
    s.colour(15);
    (2..=16).for_each(|y| s.write_at(5, y, "│"));
    (6..=64).for_each(|x| s.write_at(x, 16, "─"));
    s.write_at(5, 16, "└");
    s.write_at(5, 2, "\u{18}");
    s.write_at(65, 16, "\u{1a}");
    (1..=12u8).for_each(|i| s.write_at(i * 5 + 2, 16, "┬"));
}

/// The columns of screen row 1 the hint line is centred in: the span between the credit line's «Rada Ltd.» (2-10) and «1991»
/// (75-78), which no `DrawWindowBox` window reaches (`spec/departures.md` Hint line, R42, R44).
const HINT_SPAN: (u8, u8) = (20, 60);

/// The hint line on screen row 1, in the credit line's colours (7 on 0, 0AB6:0C5C), centred in `HINT_SPAN` and cut to it. It
/// is part of the main screen, so every copy of the screen taken after it brings it back. `DrawMainScreen`'s first
/// `DrawWindowBox` sets the window and colours again after it.
fn hint_line(s: &mut Screen, text: &str) {
    let (first, last) = HINT_SPAN;
    let span = usize::from(last - first + 1);
    // a text wider than the span is cut, so it never reaches «1991»
    let text: String = text.chars().take(span).collect();
    let len = text.chars().count();
    s.window(1, 1, 80, 25);
    s.colour(7);
    s.background(0);
    s.write_at(first + ((span - len) / 2) as u8, 1, &text);
}

/// `Random(8) shl 4 + Random(16)`, in that order (0000:5818-5833, 0000:5898-58B3).
fn pause_attribute(r: &mut dyn RandomSource) -> u8 {
    let bg = r.random(8) as u8;
    (bg << 4) + r.random(16) as u8
}

/// The pause's `RandomReal` threshold 0.0019999999999988916 (8D78 6E97 0312, 0000:5888-5891).
fn rare() -> Real48 {
    Real48::from_regs(0x8D78, 0x6E97, 0x0312)
}

/// The colours of one mode of `WriteStyledLine` (0DB6:5B45) by character class, and the blanks it writes first.
struct LineStyle {
    lead: &'static str,
    digit: u8,
    letter: u8,
    other: u8,
}

/// `advert_screen_mode` 1 (DS:469D): the three-blank lead (0DB6:5B70-5B8E), digits 0, `A`..`z` and `!` 2, the rest 14.
const OFFER: LineStyle = LineStyle { lead: "   ", digit: 0, letter: 2, other: 14 };
/// Mode 0: no lead, digits 0, `A`..`z` and `!` 6, the rest 0.
const PROGRAMS: LineStyle = LineStyle { lead: "", digit: 0, letter: 6, other: 0 };

/// `WriteStyledLine(text, pad)`: the lead and `pad` blanks in the current colour, then each character in its class's colour
/// (0DB6:5BD0-5C79), then `WriteLn`. The classes are the listing's byte ranges, 30h..39h and 41h..7Ah or 21h, read as code
/// points, so every Cyrillic letter is "other" as its CP866 byte is.
fn styled_line(s: &mut Screen, text: &str, pad: u8, style: &LineStyle) {
    s.write(style.lead); // orig: 0DB6:5B70-5B8E
    s.write(&" ".repeat(usize::from(pad))); // orig: 0DB6:5B93-5BCE
    for ch in text.chars() {
        s.colour(match ch {
            '0'..='9' => style.digit, // orig: 0DB6:5C01-5C11
            'A'..='z' | '!' => style.letter, // orig: 0DB6:5C13-5C38
            _ => style.other, // orig: 0DB6:5C3A-5C4E
        });
        s.write(&ch.to_string()); // orig: 0DB6:5C53-5C60
    }
    s.newline(); // orig: 0DB6:5C7C
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each class of `WriteStyledLine` (0DB6:5C01-5C4E) in both modes, on one line written into a blank screen: `@` (40h) sits
    /// just below 41h..7Ah, `A`, `[`, `` ` `` and `z` in it, `{` (7Bh) just past it; `ц` is "other" as its CP866 byte E6h is.
    /// No advert line holds a styled digit, so the screens' own text cannot show the digit class.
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
