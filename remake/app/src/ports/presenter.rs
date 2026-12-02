use super::messages::{MessageError, MessageId, Messages, Param, MONEY_ENDING};
use alloc::string::String;
use domain::money::{Magnitude, MoneyText};
use alloc::vec;
use alloc::vec::Vec;

/// One part of a line of text, in print order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A catalogue row, its parameters printed after its text.
    Msg(MessageId, Vec<Param>),
    /// A player's name, printed where the original concatenates it, for example before «, теперь Ваша очередь».
    Name(String),
    /// A parameter with no row before it, as in `FormatMoney(lost, 0)` + « акр. земли …» (05D0:3B34-3B62).
    Param(Param),
}

/// Text the original writes as one string: the concatenation of its pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line(pub Vec<Piece>);

impl Line {
    /// One catalogue row, no parameters.
    pub fn msg(id: &'static str) -> Line {
        Line::with(id, vec![])
    }
    /// One catalogue row and its parameters.
    pub fn with(id: &'static str, params: Vec<Param>) -> Line {
        Line::of(MessageId(id), params)
    }
    pub fn of(id: MessageId, params: Vec<Param>) -> Line {
        Line(vec![Piece::Msg(id, params)])
    }
    /// A player's name.
    pub fn name(name: &str) -> Line {
        Line(vec![Piece::Name(String::from(name))])
    }
    /// A parameter alone, printed as `Messages::param` gives it.
    pub fn param(p: Param) -> Line {
        Line(vec![Piece::Param(p)])
    }
    /// The name, then the catalogue row: «<name>, теперь Ваша очередь».
    pub fn named(name: &str, id: &'static str) -> Line {
        Line::name(name).then(Line::msg(id))
    }
    /// This line followed by `other`.
    pub fn then(mut self, other: Line) -> Line {
        self.0.extend(other.0);
        self
    }
    /// The catalogue ids of the line, in print order.
    pub fn ids(&self) -> impl Iterator<Item = MessageId> + '_ {
        self.0.iter().filter_map(|p| match p {
            Piece::Msg(id, _) => Some(*id),
            Piece::Name(_) | Piece::Param(_) => None,
        })
    }
    /// The line's text in the language of `messages`.
    pub fn text(&self, messages: &dyn Messages) -> Result<String, MessageError> {
        let mut out = String::new();
        for piece in &self.0 {
            match piece {
                Piece::Msg(id, params) => out.push_str(&messages.text(*id, params)?),
                Piece::Name(name) => out.push_str(name),
                Piece::Param(p) => out.push_str(&messages.param(p)?),
            }
        }
        Ok(out)
    }
    /// The line's text as a message box prints it (R40 item 1, `spec/departures.md`): as [`Line::text`], but each parameter
    /// without the width padding the original writes it with, and each join of a catalogue row with exactly one blank when
    /// either side has one (KOM-212).
    pub fn box_text(&self, messages: &dyn Messages) -> Result<String, MessageError> {
        let mut out = String::new();
        for piece in &self.0 {
            match piece {
                // MONEY_ENDING with a number is the ending alone, not a row followed by it
                Piece::Msg(id, params) if *id == MONEY_ENDING => push_row(&mut out, &messages.text(*id, params)?),
                Piece::Msg(id, params) => {
                    push_row(&mut out, &messages.text(*id, &[])?);
                    for p in params {
                        push_unpadded(&mut out, &messages.param(p)?);
                    }
                }
                Piece::Name(name) => out.push_str(name),
                Piece::Param(p) => push_unpadded(&mut out, &messages.param(p)?),
            }
        }
        Ok(out)
    }
}

/// `row` after `out` with exactly one blank at the join when either side has one (R40 item 1): the money ending «ь »
/// (`str_0db6_0ad2`) before « [1 - Так]» (`str_05d0_0ced`) gives one blank, not two. A row that starts the text keeps its own.
fn push_row(out: &mut String, row: &str) {
    if !out.is_empty() && (out.ends_with(' ') || row.starts_with(' ')) {
        out.truncate(out.trim_end_matches(' ').len());
        out.push(' ');
        out.push_str(row.trim_start_matches(' '));
    } else {
        out.push_str(row);
    }
}

/// `param` without its leading blanks, nor the blanks after a leading «-» (`FormatMoney` writes the sign before the padded
/// digits, 0DB6:0C91-0CA9), with exactly one blank before it whatever the row ends in: «за доставку -» gains one, and
/// «кредиторам  » (`str_05d0_0eb1`, two blanks in the original too) loses one. A number that starts the text gets none.
fn push_unpadded(out: &mut String, param: &str) {
    out.truncate(out.trim_end_matches(' ').len());
    if !out.is_empty() {
        out.push(' ');
    }
    let trimmed = param.trim_start();
    match trimmed.strip_prefix('-') {
        Some(digits) => {
            out.push('-');
            out.push_str(digits.trim_start());
        }
        None => out.push_str(trimmed),
    }
}

/// `month_abbr[1..12]` (DS:0568, 4 bytes apart).
pub const MONTH_NAMES: [MessageId; 12] = [
    MessageId("ds_0568"),
    MessageId("ds_056c"),
    MessageId("ds_0570"),
    MessageId("ds_0574"),
    MessageId("ds_0578"),
    MessageId("ds_057c"),
    MessageId("ds_0580"),
    MessageId("ds_0584"),
    MessageId("ds_0588"),
    MessageId("ds_058c"),
    MessageId("ds_0590"),
    MessageId("ds_0594"),
];
/// `weekday_name[1..7]` (DS:0514, 12 bytes apart).
pub const WEEKDAY_NAMES: [MessageId; 7] = [
    MessageId("ds_0514"),
    MessageId("ds_0520"),
    MessageId("ds_052c"),
    MessageId("ds_0538"),
    MessageId("ds_0544"),
    MessageId("ds_0550"),
    MessageId("ds_055c"),
];
/// The intro's banner «    КОММЕРСАНТЪ» (`spec/intro-credits.md` rules 4 and 5).
pub const INTRO_BANNER: MessageId = MessageId("str_0ab6_083c");
/// The empty title: of intro boxes 4 to 7, the string DS:46A2 emptied at 0AB6:08EB, and of the closing boxes, this literal
/// (0AB6:0C20).
pub const INTRO_NO_TITLE: MessageId = MessageId("str_0ab6_084c");
/// The title of `DrawMainScreen`'s window, «Коммерсантъ» (0000:1A6C).
pub const MAIN_TITLE: MessageId = MessageId("str_0000_1a55");
/// The hint line of the keys the key bar does not show (remake only, R42, R44; `spec/departures.md` Hint line).
pub const HINT_LINE: MessageId = MessageId("rmk_hint_line");
/// The toggles' notes (remake only, R67): the speed after Home or Tab, normal for divisor 2 and high for 1, and the sound after Del.
pub const SPEED_NORMAL_NOTE: MessageId = MessageId("rmk_speed_normal");
pub const SPEED_HIGH_NOTE: MessageId = MessageId("rmk_speed_high");
pub const SOUND_ON_NOTE: MessageId = MessageId("rmk_sound_on");
pub const SOUND_OFF_NOTE: MessageId = MessageId("rmk_sound_off");
/// The panel's «Сегодня :» (0000:165C).
pub const PANEL_DATE: MessageId = MessageId("str_0000_10e3");
/// The 24 blanks written over rows 3 to 6 at column 52 when the day divides by 7 (0000:16F4-1724).
pub const BLANK_ROW: MessageId = MessageId("str_0000_10ed");
/// The chart's y tick «┤» (0AB6:1651-16D9) and bar «▒▒▒» (0AB6:1782-1876).
pub const CHART_TICK: MessageId = MessageId("str_0ab6_131d");
pub const CHART_BAR: MessageId = MessageId("str_0ab6_131f");
/// The bank window's title «Банк Ivanov & Co.», its row marks `+` (money lent) and `-` (credit), and its underline (`bank.md` rule 2).
pub const BANK_TITLE: MessageId = MessageId("str_0000_1dc7");
pub const LENT_MARK: MessageId = MessageId("str_0000_1dd9");
pub const CREDIT_MARK: MessageId = MessageId("str_0000_1ddc");
pub const BANK_UNDERLINE: MessageId = MessageId("str_0000_1ddf");
/// The restaurant's window title «Color Music» (05D0:01F4).
pub const COLOR_MUSIC_TITLE: MessageId = MessageId("str_05d0_01f4");
/// `ShowHighScores`' title «Лучшие коммерсанты <year> года», header and underline (`high-scores.md` rule 17).
pub const SCORES_TITLE: MessageId = MessageId("str_0db6_3fb2");
pub const SCORES_YEAR: MessageId = MessageId("str_0db6_3fc6");
pub const SCORES_HEADER: MessageId = MessageId("str_0db6_3fcc");
pub const SCORES_UNDERLINE: MessageId = MessageId("str_0db6_4015");
/// `FormatMoney`'s « млн», « млрд», « трлн» (0DB6:0B0B-0B16), which the table's amounts print after the number (`bank.md` rule 24).
pub const MONEY_MAGNITUDES: [MessageId; 3] = [MessageId("str_0db6_0b0b"), MessageId("str_0db6_0b10"), MessageId("str_0db6_0b16")];
/// E32's «Телефон» window (05D0:421B-430F): its title, the dots and the dash of the line `surname.........ddd-dd-dd`, and the
/// keypad's four rows, the last with the 0Fh glyph.
pub const PHONE_TITLE: MessageId = MessageId("str_05d0_163e");
pub const PHONE_DOTS: MessageId = MessageId("str_05d0_1632");
pub const PHONE_DASH: MessageId = MessageId("str_05d0_163c");
pub const KEYPAD: [MessageId; 4] = [MessageId("str_05d0_1646"), MessageId("str_05d0_164d"), MessageId("str_05d0_1654"), MessageId("str_05d0_165b")];
/// «Вы неправильно», «набрали», «номер» (05D0:446A-44BE).
pub const WRONG_NUMBER: [MessageId; 3] = [MessageId("str_05d0_1682"), MessageId("str_05d0_1691"), MessageId("str_05d0_16a0")];

/// The racetrack's window title «Ипподром», a lane's « ставка  1:» before its odds, the rule under the field and the prompt «Вы
/// ставите на : » (`spec/races.md` RC1, RC2), and «лошадь по кличке » before the chosen horse.
pub const RACETRACK_TITLE: MessageId = MessageId("str_0db6_20ce");
pub const RACE_ODDS: MessageId = MessageId("str_0db6_20d7");
pub const RACE_RULE: MessageId = MessageId("str_0db6_20e3");
pub const RACE_PROMPT: MessageId = MessageId("str_0db6_2112");
pub const RACE_CHOICE: MessageId = MessageId("str_0db6_2163");
/// The race (`spec/races.md` RC3 to RC8): the bet prompt «  Сколько:», the track line of «+», the horse marker «  ♂» (two blanks
/// and 0Bh), «Круг », «На очередной круг вышла лошадь », «Лошадь » before a mishap and «Победила лошадь по кличке ».
pub const RACE_BET: MessageId = MessageId("str_0db6_2175");
pub const RACE_TRACK: MessageId = MessageId("str_0db6_21b0");
pub const RACE_HORSE: MessageId = MessageId("str_0db6_21e2");
pub const RACE_LAP: MessageId = MessageId("str_0db6_21e6");
pub const RACE_NEXT_LAP: MessageId = MessageId("str_0db6_21ec");
pub const RACE_MISHAP: MessageId = MessageId("str_0db6_220c");
pub const RACE_WINNER: MessageId = MessageId("str_0db6_2214");
/// `horse_mishap[1..3]` (DS:030E, 20 bytes apart).
pub const HORSE_MISHAPS: [MessageId; 3] = [MessageId("ds_030e"), MessageId("ds_0322"), MessageId("ds_0336")];
/// `horse_name[1..12]` (DS:027E, 12 bytes apart).
pub const HORSE_NAMES: [MessageId; 12] = [
    MessageId("ds_027e"),
    MessageId("ds_028a"),
    MessageId("ds_0296"),
    MessageId("ds_02a2"),
    MessageId("ds_02ae"),
    MessageId("ds_02ba"),
    MessageId("ds_02c6"),
    MessageId("ds_02d2"),
    MessageId("ds_02de"),
    MessageId("ds_02ea"),
    MessageId("ds_02f6"),
    MessageId("ds_0302"),
];

/// The casino's window title «Казино» and its menu «F1 - Однорукий Джо    F2 - Рулетка  Esc - Выход», whose catalogue text labels the
/// digits (R36) (`spec/casino.md` C1).
pub const CASINO_TITLE: MessageId = MessageId("str_0db6_3204");
pub const CASINO_MENU: MessageId = MessageId("str_0db6_320b");
/// The slot machine's window title «Однорукий Джо», its payout table's four rows and its reel frame's top, side, divider and
/// bottom (C5, 0DB6:3542-364F).
pub const SLOT_TITLE: MessageId = MessageId("str_0db6_325b");
pub const SLOT_TABLE: [MessageId; 4] =
    [MessageId("str_0db6_3269"), MessageId("str_0db6_328e"), MessageId("str_0db6_32a8"), MessageId("str_0db6_32c2")];
pub const REEL_FRAME: [MessageId; 4] =
    [MessageId("str_0db6_32dc"), MessageId("str_0db6_32e6"), MessageId("str_0db6_32f0"), MessageId("str_0db6_32fa")];
/// The blank on each side of a reel's glyph (`DrawReelSymbol`, 0DB6:2A89) and the lamp and sparkle glyph `#$0F` (0DB6:2B51).
pub const REEL_BLANK: MessageId = MessageId("str_0db6_2a89");
pub const SPARKLE: MessageId = MessageId("str_0db6_2b51");
/// «Ваша Ставка:» (C3), «У Вас на счету :» (C4), «ВЫ ПРОИГРАЛИ!» and «ВАШ ВЫИГРЫШ : » (C8).
pub const BET_PROMPT: MessageId = MessageId("str_0db6_2d74");
pub const BALANCE: MessageId = MessageId("str_0db6_2ee9");
pub const SLOT_LOSS: MessageId = MessageId("str_0db6_3304");
pub const SLOT_WIN: MessageId = MessageId("str_0db6_3312");
/// The roulette's window title «Рулетка», its help lines (the R36 addendum's wording in uk) and the separator under them (C10,
/// 0DB6:3A22-3AE5).
pub const ROULETTE_TITLE: MessageId = MessageId("str_0db6_3321");
pub const ROULETTE_HELP: [MessageId; 5] = [
    MessageId("str_0db6_3329"),
    MessageId("str_0db6_3352"),
    MessageId("str_0db6_337b"),
    MessageId("str_0db6_3391"),
    MessageId("str_0db6_339d"),
];
/// The 34 blanks that clear the bet row and «Вы ставите на » (C11, 0DB6:3B0A-3B28).
pub const ROULETTE_CLEAR: MessageId = MessageId("str_0db6_33c2");
pub const ROULETTE_ASK: MessageId = MessageId("str_0db6_33e5");
/// The echoes of the bet kind and the answers (C11): « цвет - », « F2 - », « Чет», « Нечет», «Красный», «Черный».
pub const COLOUR_ECHO: MessageId = MessageId("str_0db6_3414");
pub const PARITY_ECHO: MessageId = MessageId("str_0db6_344c");
pub const EVEN: MessageId = MessageId("str_0db6_3453");
pub const ODD: MessageId = MessageId("str_0db6_3458");
pub const RED: MessageId = MessageId("str_0db6_343d");
pub const BLACK: MessageId = MessageId("str_0db6_3445");
/// «Число:      » (C11, 0DB6:3C8B-3C97).
pub const NUMBER_PROMPT: MessageId = MessageId("str_0db6_345f");

/// «Рынок» (`spec/market.md` rule 2).
pub const MARKET_TITLE: MessageId = MessageId("str_0000_284c");
pub const MARKET_HEADING: MessageId = MessageId("str_0000_2852");
pub const MARKET_UNDERLINE: MessageId = MessageId("str_0000_287b");
pub const MARKET_DOT: MessageId = MessageId("str_0000_28a8");
pub const MARKET_BAR: MessageId = MessageId("str_0000_28ab");
pub const MARKET_ROOMS: MessageId = MessageId("str_0000_28b3");
pub const MARKET_HELP: MessageId = MessageId("str_0000_28bc");
/// The secretary's window title, rule line, table header and row names (`spec/turn-calendar.md` rule 28).
pub const SECRETARY_TITLE: MessageId = MessageId("str_0000_50dd");
pub const SECRETARY_RULE: MessageId = MessageId("str_0000_5221");
pub const SECRETARY_HEADER: MessageId = MessageId("str_0000_524f");
pub const SECRETARY_OIL: MessageId = MessageId("str_0000_5284");
pub const SECRETARY_LAND: MessageId = MessageId("str_0000_528c");
/// The pause screen's two texts (`spec/turn-calendar.md` rule 24.3).
pub const PAUSE_TITLE: MessageId = MessageId("str_0000_5796");
pub const PAUSE_TEXT: MessageId = MessageId("str_0000_57ac");
/// The author box's text rows, top to bottom: the original's `lines[1..4]` built from DS:0354 (`spec/intro-credits.md` rule 14),
/// then the remaster credit as in the start notice, between two blank rows (`None`) (R59, `spec/departures.md`).
pub const AUTHOR_LINES: [Option<MessageId>; 8] = [
    Some(MessageId("ds_0354")),
    Some(MessageId("ds_0367")),
    Some(MessageId("ds_037a")),
    Some(MessageId("ds_038d")),
    None,
    Some(MessageId("rmk_credit_remaster")),
    Some(MessageId("rmk_credit_github")),
    None,
];
/// The author box's height on screen: its text rows and the shadow row under them.
pub const AUTHOR_BOX_ROWS: u8 = AUTHOR_LINES.len() as u8 + 1;
/// The toolkit advert's titles (`spec/intro-credits.md` rule 18): screen 1's window and screen 2's.
pub const ADVERT_TITLE: MessageId = MessageId("str_0db6_5c91");
pub const ADVERT_MORE_TITLE: MessageId = MessageId("str_0db6_6045");
/// Screen 1's lines, each a `WriteStyledLine(s, pad)` call (0DB6:5B45) with its `pad` blanks, top to bottom; `None` is the bare
/// `WriteLn` between them (0DB6:621D-62F5).
pub const ADVERT_LINES: [(Option<MessageId>, u8); 18] = [
    (Some(MessageId("str_0db6_5ca9")), 0),
    (Some(MessageId("str_0db6_5ceb")), 0x13),
    (Some(MessageId("str_0db6_5d00")), 2),
    (Some(MessageId("str_0db6_5d36")), 3),
    (Some(MessageId("str_0db6_5d63")), 3),
    (Some(MessageId("str_0db6_5d97")), 5),
    (Some(MessageId("str_0db6_5dc9")), 3),
    (Some(MessageId("str_0db6_5e01")), 5),
    (Some(MessageId("str_0db6_5e37")), 0),
    (Some(MessageId("str_0db6_5e7a")), 0),
    (Some(MessageId("str_0db6_5ebd")), 0),
    (Some(MessageId("str_0db6_5ee6")), 8),
    (Some(MessageId("str_0db6_5f0a")), 0),
    (Some(MessageId("str_0db6_5f4a")), 0),
    (Some(MessageId("str_0db6_5f8a")), 0),
    (Some(MessageId("str_0db6_5fcb")), 0),
    (None, 0),
    (Some(MessageId("str_0db6_5ff9")), 0x10),
];
/// Screen 1's contact line, written plain after its styled lines (0DB6:62F8-630D).
pub const ADVERT_CONTACT: MessageId = MessageId("str_0db6_6014");
/// Screen 2's lines, `WriteStyledLine(s, pad)` calls as `ADVERT_LINES` (0DB6:6347-63A4).
pub const ADVERT_MORE_LINES: [(MessageId, u8); 8] = [
    (MessageId("str_0db6_6050"), 0),
    (MessageId("str_0db6_605b"), 3),
    (MessageId("str_0db6_609b"), 3),
    (MessageId("str_0db6_60dc"), 0x11),
    (MessageId("str_0db6_6111"), 0x11),
    (MessageId("str_0db6_6145"), 0x11),
    (MessageId("str_0db6_616d"), 3),
    (MessageId("str_0db6_61a5"), 3),
];
/// `car_name[1..11]` (DS:1705, stride 13; `spec/car.md` C1).
pub const CAR_NAMES: [MessageId; 11] = [
    MessageId("ds_1705"),
    MessageId("ds_1712"),
    MessageId("ds_171f"),
    MessageId("ds_172c"),
    MessageId("ds_1739"),
    MessageId("ds_1746"),
    MessageId("ds_1753"),
    MessageId("ds_1760"),
    MessageId("ds_176d"),
    MessageId("ds_177a"),
    MessageId("ds_1787"),
];

/// «Біржа» (`spec/exchange.md` rule 1): the title, the two spaces before each price row, the underline, and the land and oil
/// lines around their prices.
pub const EXCHANGE_TITLE: MessageId = MessageId("str_0000_31da");
pub const EXCHANGE_ROW_LEAD: MessageId = MessageId("str_0000_31e0");
pub const EXCHANGE_UNDERLINE: MessageId = MessageId("str_0000_31e3");
pub const EXCHANGE_LAND: MessageId = MessageId("str_0000_3218");
pub const EXCHANGE_ACRE: MessageId = MessageId("str_0000_3227");
pub const EXCHANGE_OIL: MessageId = MessageId("str_0000_322f");
pub const EXCHANGE_BARREL: MessageId = MessageId("str_0000_323e");
/// «Ваша Власність» (`spec/exchange.md` rule 14): the title, the heading and its rule line, the four rows' texts and the hint.
pub const PROPERTY_TITLE: MessageId = MessageId("str_0000_412d");
pub const PROPERTY_HEADING: MessageId = MessageId("str_0000_4140");
pub const PROPERTY_UNDERLINE: MessageId = MessageId("str_0000_4163");
pub const PROPERTY_HOUSE: MessageId = MessageId("str_0000_4183");
pub const PROPERTY_ROOMS: MessageId = MessageId("str_0000_418b");
pub const PROPERTY_CAR: MessageId = MessageId("str_0000_419e");
pub const PROPERTY_LAND: MessageId = MessageId("str_0000_41ad");
pub const PROPERTY_ACRES: MessageId = MessageId("str_0000_41c5");
pub const PROPERTY_OIL: MessageId = MessageId("str_0000_41cc");
pub const PROPERTY_BARRELS: MessageId = MessageId("str_0000_41e4");
pub const PROPERTY_HINT: MessageId = MessageId("str_0000_41ee");

/// One row of the market's list: `Str(car_price[k]:6:0)` and `Str(house_price[k]:7:0)` (rule 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarketRow {
    pub car_price: String,
    pub house_price: String,
}

/// The market's two columns (rule 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarketColumn {
    Cars,
    Houses,
}

/// One line of the racetrack's field: the horse's name and `Str(odds:1:1)` (`spec/races.md` RC1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaceLane {
    pub horse: MessageId,
    pub odds: String,
}

/// The main-screen panel (`spec/turn-calendar.md` rule 8, `spec/bank.md` rule 21) of the current player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    /// The date, which the presenter writes as `day:2`, '-', the month's abbreviation, '-', `year` (0000:165C-16AF).
    pub day: u16,
    /// 1 to 12
    pub month: u16,
    pub year: u16,
    /// 1 (Monday) to 7, and the colour its name is written in (0000:16BE-16D2).
    pub weekday: u8,
    pub weekday_colour: u8,
    /// Rows 3 to 6 at column 52 are blanked before the lines are written (0000:16F4-1724).
    pub blank_rows: bool,
    /// The account, fee, rate and BC lines in screen order, each its label and value.
    pub stats: Vec<Line>,
}

/// One row of the score table (`high-scores.md` rule 17), each field as `ShowHighScores` prints it before its width.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreLine {
    pub name: String,
    /// `FormatMoney(x, 0)`: no money word.
    pub grobl: MoneyText,
    pub land: MoneyText,
    pub oil: MoneyText,
    /// `FormatHMS`
    pub time: String,
    pub date: String,
    pub score: u16,
}

/// A view model: what is on the screen, never where (`docs/architecture.md` § 4). The presenter owns the geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    /// Text that the screen it belongs to places by its first id.
    Text(Line),
    /// Intro box `i` (1 to 7) with its title, `DrawWindowBox(4i, i+1, 80-4i, 24-2i, title)` in the box's own colours
    /// (`spec/intro-credits.md` rule 3); box 1 first clears the screen to cyan.
    IntroBox { i: u8, title: Line },
    /// Step `i` (1 to 15) of the banner: `TextColor(i)` and `WriteAt(3, 1, Copy(banner, 16 - i, 15))` (rule 4).
    IntroBanner(u8),
    /// Letter `letter` (4 to 15) of the banner at `(letter + 2, 1)`, in colour `(letter - 4) mod 6 + 1` when `lit`, else in
    /// colour 0 (rule 5).
    IntroLetter { letter: u8, lit: bool },
    /// Closing box `i` (10 down to 1), `DrawWindowBox(3i, i+1, 80-3i, 24-i, '')` in the frame colours (rule 6).
    IntroBoxClose(u8),
    /// `MessageBox(title, text)` (0DB6:0909), a one-line modal box. The key it waits for follows.
    MessageBox { title: Line, text: Line },
    /// `DrawMainScreen` (0000:1A62): the title window and the three panels of the turn screen, with the remake's hint line on
    /// screen row 1 (R42, R44).
    MainScreen,
    /// `NewYearScreen` puts back the screen it saved before its charts (0AB6:1A3C-1A50), the main screen.
    MainScreenRestore,
    Panel(Panel),
    /// A price chart's y label (`spec/exchange.md` rule 29): its screen row (odd, 3 to 15) and `Str(x:3:0)`.
    ChartLabel { row: u8, label: String },
    /// A price chart's twelve month names on its bottom row, all drawn before the first bar (0AB6:16E4-171B).
    ChartMonths,
    /// A price chart's bar: its month's column, 1 to 12, and its height in rows (rule 28).
    ChartBar { month: u8, height: i32 },
    /// The bank window (`spec/bank.md` rule 2): the balances of month slots 1 to 12, each `Str(x:10:0)`.
    BankTable { lent: Vec<String>, credit: Vec<String> },
    /// The screen is saved, `Move(B800:0000, DS:2CBA, 4000)` (0000:198E-19A1), before the daily events.
    SaveScreen,
    /// `Window(2, 3, 79, 23)`, then the saved screen copied back, `Move(DS:2CBA, B800:0000, 4000)` (0000:19AB-19CF): the cells
    /// only, not the window, the cursor or the colours.
    RestoreScreen,
    /// The restaurant's «Color Music» window, `DrawWindow(30, 12, 50, 20)` (05D0:03CC-03DD, `spec/restaurant.md` R4).
    ColorMusic,
    /// One note's colours (`spec/comcase-cmr.md` rule 2): row `colour` cleared in `colour`, then a blank at each spot, in
    /// window coordinates as `WriteAt` takes them.
    MusicColours { colour: u8, spots: Vec<(u8, u8)> },
    /// `TextBackground(colour)`: what is written next has this background (the restaurant's bill, 05D0:0B73-0B7D).
    TextBackground(u8),
    /// A refused line is read again from where its entry started: `ReadReal` and `ReadInt` go back to the cursor they saved after
    /// the prompt and clear the rest of the row (WhereX/WhereY 0DB6:0243, 0DB6:0070; GotoXY and ClrEol 0DB6:025F-0264,
    /// 0DB6:008C-0091; out of range 0DB6:0341-0346, 0DB6:012A-012F). Nothing left of that point is drawn again.
    LineAgain,
    /// `ShowHighScores(n)` (0DB6:40CB) after its screen save: the window titled with `year` (2000 + n), the header, the underline
    /// and the rows that hold an entry, in table order (R40 item 2); `highlight` is the row drawn in colour 4 (rule 18).
    HighScores { year: u16, rows: Vec<ScoreLine>, highlight: Option<u8> },
    /// The screen saved by `View::SaveScreen` copied back (0DB6:43CF-43EA): the cells only, with no `Window` call, so unlike
    /// `View::RestoreScreen` the score window stays the current one.
    HighScoresClose,
    /// E32's «Телефон» window and its keypad (05D0:4167-430F): the caller's `surname[1..18]` row and the number's seven digits.
    Phone { surname: MessageId, number: [u8; 7] },
    /// A dialled digit on the keypad, in colour 4 when `lit`, then the same in colour 0 (05D0:4352-443D).
    PhoneKey { digit: u8, lit: bool },
    /// The key read for the number's `place` (1 to 7), shown in the keypad's display row in the cell of that place, the dash
    /// before places 4 and 6 with it (R66); `key` is the character typed, or «·» for a key that types none or a character outside
    /// the line rule (`is_line_char`, R29), such as «№», «€» or «°» (R41).
    PhoneTyped { place: u8, key: char },
    /// «Вы неправильно набрали номер» after a wrong digit (05D0:4456-44BE).
    WrongNumber,
    /// A toggle's one-line note on the main screen (remake only, R67), replacing a note still shown; it stays until
    /// `ToggleNoteEnd` or until any other view but `Panel` draws, which put back the cells under it first.
    ToggleNote { text: MessageId },
    /// The toggle note's end: the cells under it put back; nothing when no note shows.
    ToggleNoteEnd,
    /// The racetrack's field (`spec/races.md` RC1, RC2): the window «Ипподром», lanes 1 to 4 in order, the rule and the prompt.
    Racetrack { lanes: Vec<RaceLane> },
    /// The lane chosen at the racetrack (RC2): «лошадь по кличке » and the horse's name.
    RaceChoice { horse: MessageId },
    /// RC3: `WriteAt(45, 6, «  Сколько:»)`; the bet's line read follows.
    RaceBetPrompt,
    /// RC3, once the stake is taken: the track line of «+» and `WriteLn`.
    RaceTrack,
    /// RC5: `TextColor(lane + 1)` and the marker at `WriteAt(col, lane + 8)`, `col` being `Round(pos) - 2` before the move.
    RaceMarker { lane: u8, col: u8 },
    /// RC5, a lap: rows `lane + 8` and 14 cleared, then «Круг » and `lap` at (1, 14); the tone follows.
    RaceLap { lane: u8, lap: u8 },
    /// RC5, after the lap's tone: «На очередной круг вышла лошадь » and the horse's name at (9, 14).
    RaceNextLap { horse: MessageId },
    /// RC5: «Лошадь », the name and the mishap at (9, 15), in the colour last set.
    RaceMishap { horse: MessageId, mishap: MessageId },
    /// RC8: row 14 cleared, then «Победила лошадь по кличке » and the winner's name at (1, 14).
    RaceWinner { horse: MessageId },
    /// The casino's window «Казино» and its menu (`spec/casino.md` C1).
    Casino,
    /// `FillWindow($B2)` after the casino's menu key (C2): the current window filled with `▓`, the menu gone.
    CasinoFill,
    /// The slot machine's window «Однорукий Джо», its payout table and its empty reel frame (C5).
    SlotMachine,
    /// `DrawReels` (0DB6:2AF9): the three reel values, 1 to 10, left to right.
    Reels([u8; 3]),
    /// `SpinAnimation` (0DB6:2B53): the lamp at `lamp` (1 to 7) lit, the one at `previous` unlit, then three sparkles, each its
    /// column offset (0 to 6) and colour (2 to 15).
    SpinLamps { lamp: u8, previous: u8, sparkles: [(u8, u8); 3] },
    /// `AskBet`'s prompt (C3): its row cleared and «Ваша Ставка:» written; the line read follows.
    BetPrompt,
    /// `ShowBalance` (C4): its row cleared and «У Вас на счету :» with `FormatMoney(player_money[p], 1)`.
    Balance(Line),
    /// «ВЫ ПРОИГРАЛИ!» (C8).
    SlotLoss,
    /// «ВАШ ВЫИГРЫШ : » with `FormatMoney(bet * mult, 1)` (C8).
    SlotWin(Line),
    /// The roulette's window «Рулетка», its 36 cells drawn by `DrawRouletteCell(0..35)`, then its help lines and separator in
    /// colour 2 on background 1 (C10, 0DB6:3A10-3AE5).
    RouletteBoard,
    /// `DrawRouletteCell(n)` (0DB6:2CB8): the ball's cell `n` and, in colour 15, the cell before it (35 before 0).
    RouletteCell(u8),
    /// The bet row cleared and «Вы ставите на » (C11, 0DB6:3AEE-3B28 after the balance).
    RouletteAsk,
    /// An echo written at the cursor: the bet kind's « цвет - » or « F2 - », or the parity's « Чет» or « Нечет» (C11).
    RouletteEcho(MessageId),
    /// The colour answer: «Черный» in colour 0 when `black`, else «Красный» in colour 4 (C11, 0DB6:3B83-3BCC).
    RouletteColour { black: bool },
    /// `MarketBuyCarOrHouse`'s window «Рынок» (`spec/market.md` rule 2): the heading, the underline, row `k` for each of `rows`
    /// (its car name `CAR_NAMES[k - 1]`), a blank row and the help line.
    Market { rows: Vec<MarketRow> },
    /// The market's cursor on item `item` of `column` (rule 4): the car name of the item, or «-комн. -», written in colour 0 on
    /// 15 when `lit`, else in 14 on 1.
    MarketCell { column: MarketColumn, item: u8, lit: bool },
    /// `ExchangeBuy`'s window «Біржа» (`spec/exchange.md` rule 1): the month numbers 1 to 12, the rows of `Round(land_price_history[i])`
    /// and `Round(oil_price_history[i])` for months 1 to `month` (`land` and `oil` hold them), the underline, the land line with
    /// `Round(land_price)` and the oil line with `Round(oil_price_bc[0])`, each `Write(x:5)`, then a blank row.
    Exchange { land: Vec<i32>, oil: Vec<i32>, land_price: i32, oil_price: i32 },
    /// The property screen's window «Ваша Власність» (`spec/exchange.md` rule 14): the heading and its rule line; the house row
    /// with its rooms and `FormatMoney(house_value, 1)`, the car row with its model `CAR_NAMES[k - 1]` and `FormatMoney(car_value,
    /// 1)`, each only when `Some`; the land and oil rows with `FormatMoney(x, 0)`; a blank row and the hint.
    Property { house: Option<(u8, Param)>, car: Option<(u8, Param)>, land: Param, oil: Param },
    /// «Число:      » at (16, 7) and the cursor to (23, 7), where the number is read (C11, 0DB6:3C8B-3CA0).
    RouletteNumberPrompt,
    /// `SecretaryReport`'s window «Секретар» (`spec/turn-calendar.md` rule 28): the `reminders` and the rule line in colour 3,
    /// then in colour 0 the header and the oil and land rows, each bought, sold and result written in 14, 14 and 15 columns.
    Secretary { reminders: Vec<Line>, oil: [Param; 3], land: [Param; 3] },
    /// The pause screen's start (`spec/turn-calendar.md` rule 24.1, 24.2): the screen saved in the pause's own copy, background
    /// 0, and the first attribute and character drawn from the presenter's own generator (`spec/departures.md`, Pause screen draws).
    PauseBegin,
    /// One frame of the pause (rule 24.3): decoration cells from the presenter's own generator, then the two texts and `secs`.
    Pause { secs: u16 },
    /// The pause screen's end (rule 24.4): colours 14 on 1 and the pause's copy of the screen put back.
    PauseEnd,
    /// One step of the author box (`spec/intro-credits.md` rule 15, widened by R59): the cells under it kept, then
    /// `AUTHOR_LINES` on rows `bottom - 8` to `bottom - 1`, each centred in columns 16 to 62, digits 1Fh and the rest 12h, and
    /// the shadow, attribute 07h over the character under, on row `bottom` (columns 17 to 63) and column 63 (rows `bottom - 7`
    /// to `bottom`). Only rows up to 25 are drawn; `bottom` is at least `AUTHOR_BOX_ROWS`.
    AuthorBox { bottom: u8 },
    /// The cells the last `AuthorBox` kept, put back.
    AuthorBoxOff,
    /// `ShowToolkitAdvert`'s first screen (`spec/intro-credits.md` rule 18, 0DB6:61D6-630D): the whole screen `▓` in 6 on 2,
    /// the window «Rada Ltd. Пропонує...» in the frame colours, `ADVERT_LINES` in `WriteStyledLine`'s mode 1 and
    /// `ADVERT_CONTACT` in colour 0. The key it waits for follows.
    ToolkitAdvert,
    /// Its second screen (0DB6:6323-63A4): frame background 3, title colour 4, the window «КРІМ ТОГО» one row taller than the
    /// original's so that all of `ADVERT_MORE_LINES` stays in view (R63), the lines in mode 0. The key it waits for follows.
    ToolkitAdvertMore,
}

impl View {
    /// The catalogue ids the view shows, in print order.
    pub fn ids(&self) -> Vec<MessageId> {
        match self {
            View::Text(line) => line.ids().collect(),
            View::IntroBox { title, .. } => title.ids().collect(),
            View::IntroBanner(_) | View::IntroLetter { .. } => vec![INTRO_BANNER],
            View::IntroBoxClose(_) => vec![INTRO_NO_TITLE],
            View::MessageBox { title, text } => title.ids().chain(text.ids()).collect(),
            View::MainScreen => vec![HINT_LINE, MAIN_TITLE],
            View::MainScreenRestore => vec![],
            View::Panel(p) => {
                let mut ids = vec![PANEL_DATE, MONTH_NAMES[usize::from(p.month) - 1], WEEKDAY_NAMES[usize::from(p.weekday) - 1]];
                if p.blank_rows {
                    ids.push(BLANK_ROW);
                }
                ids.extend(p.stats.iter().flat_map(|l| l.ids()));
                ids
            }
            View::ChartLabel { .. } => vec![CHART_TICK],
            View::ChartMonths => MONTH_NAMES.to_vec(),
            View::ChartBar { .. } => vec![CHART_BAR],
            View::BankTable { .. } => vec![BANK_TITLE, LENT_MARK, CREDIT_MARK, BANK_UNDERLINE],
            View::SaveScreen | View::RestoreScreen | View::LineAgain | View::HighScoresClose => vec![],
            View::PauseBegin | View::PauseEnd | View::AuthorBoxOff => vec![],
            View::AuthorBox { .. } => AUTHOR_LINES.iter().flatten().copied().collect(),
            View::ToolkitAdvert => {
                [ADVERT_TITLE].into_iter().chain(ADVERT_LINES.iter().filter_map(|&(id, _)| id)).chain([ADVERT_CONTACT]).collect()
            }
            View::ToolkitAdvertMore => [ADVERT_MORE_TITLE].into_iter().chain(ADVERT_MORE_LINES.iter().map(|&(id, _)| id)).collect(),
            View::Pause { .. } => vec![PAUSE_TITLE, PAUSE_TEXT],
            View::ColorMusic => vec![COLOR_MUSIC_TITLE],
            View::MusicColours { .. } | View::TextBackground(_) | View::PhoneKey { .. } => vec![],
            View::Phone { surname, .. } => [PHONE_TITLE, *surname, PHONE_DOTS, PHONE_DASH, PHONE_DASH].into_iter().chain(KEYPAD).collect(),
            View::PhoneTyped { place: 4 | 6, .. } => vec![PHONE_DASH],
            View::PhoneTyped { .. } => vec![],
            View::WrongNumber => WRONG_NUMBER.to_vec(),
            View::ToggleNote { text } => vec![*text],
            View::ToggleNoteEnd => vec![],
            View::Racetrack { lanes } => {
                let mut ids = vec![RACETRACK_TITLE];
                ids.extend(lanes.iter().flat_map(|l| [l.horse, RACE_ODDS]));
                ids.extend([RACE_RULE, RACE_PROMPT]);
                ids
            }
            View::RaceChoice { horse } => vec![RACE_CHOICE, *horse],
            View::RaceBetPrompt => vec![RACE_BET],
            View::RaceTrack => vec![RACE_TRACK],
            View::RaceMarker { .. } => vec![RACE_HORSE],
            View::RaceLap { .. } => vec![RACE_LAP],
            View::RaceNextLap { horse } => vec![RACE_NEXT_LAP, *horse],
            View::RaceMishap { horse, mishap } => vec![RACE_MISHAP, *horse, *mishap],
            View::RaceWinner { horse } => vec![RACE_WINNER, *horse],
            View::Casino => vec![CASINO_TITLE, CASINO_MENU],
            View::CasinoFill => vec![],
            View::SlotMachine => {
                let [top, side, divider, bottom] = REEL_FRAME;
                [SLOT_TITLE].into_iter().chain(SLOT_TABLE).chain([top, side, divider, side, divider, side, bottom]).collect()
            }
            View::Reels(_) => vec![REEL_BLANK; 6],
            View::SpinLamps { .. } => vec![SPARKLE; 5],
            View::BetPrompt => vec![BET_PROMPT],
            View::Balance(line) | View::SlotWin(line) => line.ids().collect(),
            View::SlotLoss => vec![SLOT_LOSS],
            View::RouletteBoard => [ROULETTE_TITLE].into_iter().chain(ROULETTE_HELP).collect(),
            View::RouletteCell(_) => vec![],
            View::RouletteAsk => vec![ROULETTE_CLEAR, ROULETTE_ASK],
            View::RouletteEcho(id) => vec![*id],
            View::RouletteColour { black } => vec![if *black { BLACK } else { RED }],
            View::RouletteNumberPrompt => vec![NUMBER_PROMPT],
            View::Secretary { reminders, .. } => {
                let mut ids = vec![SECRETARY_TITLE];
                ids.extend(reminders.iter().flat_map(|l| l.ids()));
                ids.extend([SECRETARY_RULE, SECRETARY_HEADER, SECRETARY_OIL, SECRETARY_LAND]);
                ids
            }
            View::Market { rows } => {
                let mut ids = vec![MARKET_TITLE, MARKET_HEADING, MARKET_UNDERLINE];
                ids.extend(CAR_NAMES.iter().zip(rows).flat_map(|(&car, _)| [MARKET_DOT, car, MARKET_BAR, MARKET_ROOMS]));
                ids.push(MARKET_HELP);
                ids
            }
            View::MarketCell { column: MarketColumn::Cars, item, .. } => vec![CAR_NAMES[usize::from(*item) - 1]],
            View::MarketCell { column: MarketColumn::Houses, .. } => vec![MARKET_ROOMS],
            View::Exchange { .. } => vec![
                EXCHANGE_TITLE,
                EXCHANGE_ROW_LEAD,
                EXCHANGE_ROW_LEAD,
                EXCHANGE_UNDERLINE,
                EXCHANGE_LAND,
                EXCHANGE_ACRE,
                EXCHANGE_OIL,
                EXCHANGE_BARREL,
            ],
            View::Property { house, car, .. } => {
                let mut ids = vec![PROPERTY_TITLE, PROPERTY_HEADING, PROPERTY_UNDERLINE];
                if house.is_some() {
                    ids.extend([PROPERTY_HOUSE, PROPERTY_ROOMS]);
                }
                if let Some((k, _)) = car {
                    ids.extend([PROPERTY_CAR, CAR_NAMES[usize::from(*k) - 1]]);
                }
                ids.extend([PROPERTY_LAND, PROPERTY_ACRES, PROPERTY_OIL, PROPERTY_BARRELS, PROPERTY_HINT]);
                ids
            }
            View::HighScores { rows, .. } => {
                let mut ids = vec![SCORES_TITLE, SCORES_YEAR, SCORES_HEADER, SCORES_UNDERLINE];
                for (i, id) in MONEY_MAGNITUDES.into_iter().enumerate() {
                    let used = rows.iter().flat_map(|r| [&r.grobl, &r.land, &r.oil]).any(|x| magnitude_index(x) == Some(i));
                    if used {
                        ids.push(id);
                    }
                }
                ids
            }
        }
    }
}

/// The index in `MONEY_MAGNITUDES` of the word an amount prints after its number, if any.
pub fn magnitude_index(x: &MoneyText) -> Option<usize> {
    match x.magnitude() {
        Magnitude::Million => Some(0),
        Magnitude::Billion => Some(1),
        Magnitude::Trillion => Some(2),
        Magnitude::Units { .. } | Magnitude::Exponent => None,
    }
}

/// What the presenter sounds itself. Tones go through `Speaker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundCue {
    /// `Beep` (0DB6:01BC) is `Write(#7)`: a character sent to the screen, so the terminal's bell.
    Beep,
}

/// View models and message ids; no layout, no sentences.
pub trait Presenter {
    fn show(&mut self, view: View);
    fn cue(&mut self, cue: SoundCue);
}
