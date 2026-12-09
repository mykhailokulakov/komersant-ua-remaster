use super::messages::{MessageError, MessageId, Messages, Param, MONEY_ENDING};
use alloc::string::String;
use domain::money::{Magnitude, MoneyText};
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Msg(MessageId, Vec<Param>),
    Name(String),
    Param(Param),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line(pub Vec<Piece>);

impl Line {
    pub fn msg(id: &'static str) -> Line {
        Line::with(id, vec![])
    }
    pub fn with(id: &'static str, params: Vec<Param>) -> Line {
        Line::of(MessageId(id), params)
    }
    pub fn of(id: MessageId, params: Vec<Param>) -> Line {
        Line(vec![Piece::Msg(id, params)])
    }
    pub fn name(name: &str) -> Line {
        Line(vec![Piece::Name(String::from(name))])
    }
    pub fn param(p: Param) -> Line {
        Line(vec![Piece::Param(p)])
    }
    pub fn named(name: &str, id: &'static str) -> Line {
        Line::name(name).then(Line::msg(id))
    }
    pub fn then(mut self, other: Line) -> Line {
        self.0.extend(other.0);
        self
    }
    pub fn ids(&self) -> impl Iterator<Item = MessageId> + '_ {
        self.0.iter().filter_map(|p| match p {
            Piece::Msg(id, _) => Some(*id),
            Piece::Name(_) | Piece::Param(_) => None,
        })
    }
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
    pub fn box_text(&self, messages: &dyn Messages) -> Result<String, MessageError> {
        let mut out = String::new();
        for piece in &self.0 {
            match piece {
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

fn push_row(out: &mut String, row: &str) {
    if !out.is_empty() && (out.ends_with(' ') || row.starts_with(' ')) {
        out.truncate(out.trim_end_matches(' ').len());
        out.push(' ');
        out.push_str(row.trim_start_matches(' '));
    } else {
        out.push_str(row);
    }
}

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
pub const WEEKDAY_NAMES: [MessageId; 7] = [
    MessageId("ds_0514"),
    MessageId("ds_0520"),
    MessageId("ds_052c"),
    MessageId("ds_0538"),
    MessageId("ds_0544"),
    MessageId("ds_0550"),
    MessageId("ds_055c"),
];
pub const INTRO_BANNER: MessageId = MessageId("str_0ab6_083c");
pub const INTRO_NO_TITLE: MessageId = MessageId("str_0ab6_084c");
pub const MAIN_TITLE: MessageId = MessageId("str_0000_1a55");
pub const HINT_LINE: MessageId = MessageId("rmk_hint_line");
pub const SPEED_NORMAL_NOTE: MessageId = MessageId("rmk_speed_normal");
pub const SPEED_HIGH_NOTE: MessageId = MessageId("rmk_speed_high");
pub const SOUND_ON_NOTE: MessageId = MessageId("rmk_sound_on");
pub const SOUND_OFF_NOTE: MessageId = MessageId("rmk_sound_off");
pub const PANEL_DATE: MessageId = MessageId("str_0000_10e3");
pub const BLANK_ROW: MessageId = MessageId("str_0000_10ed");
pub const CHART_TICK: MessageId = MessageId("str_0ab6_131d");
pub const CHART_BAR: MessageId = MessageId("str_0ab6_131f");
pub const BANK_TITLE: MessageId = MessageId("str_0000_1dc7");
pub const LENT_MARK: MessageId = MessageId("str_0000_1dd9");
pub const CREDIT_MARK: MessageId = MessageId("str_0000_1ddc");
pub const BANK_UNDERLINE: MessageId = MessageId("str_0000_1ddf");
pub const COLOR_MUSIC_TITLE: MessageId = MessageId("str_05d0_01f4");
pub const SCORES_TITLE: MessageId = MessageId("str_0db6_3fb2");
pub const SCORES_YEAR: MessageId = MessageId("str_0db6_3fc6");
pub const SCORES_HEADER: MessageId = MessageId("str_0db6_3fcc");
pub const SCORES_UNDERLINE: MessageId = MessageId("str_0db6_4015");
pub const MONEY_MAGNITUDES: [MessageId; 3] = [MessageId("str_0db6_0b0b"), MessageId("str_0db6_0b10"), MessageId("str_0db6_0b16")];
pub const PHONE_TITLE: MessageId = MessageId("str_05d0_163e");
pub const PHONE_DOTS: MessageId = MessageId("str_05d0_1632");
pub const PHONE_DASH: MessageId = MessageId("str_05d0_163c");
pub const KEYPAD: [MessageId; 4] = [MessageId("str_05d0_1646"), MessageId("str_05d0_164d"), MessageId("str_05d0_1654"), MessageId("str_05d0_165b")];
pub const WRONG_NUMBER: [MessageId; 3] = [MessageId("str_05d0_1682"), MessageId("str_05d0_1691"), MessageId("str_05d0_16a0")];

pub const RACETRACK_TITLE: MessageId = MessageId("str_0db6_20ce");
pub const RACE_ODDS: MessageId = MessageId("str_0db6_20d7");
pub const RACE_RULE: MessageId = MessageId("str_0db6_20e3");
pub const RACE_PROMPT: MessageId = MessageId("str_0db6_2112");
pub const RACE_CHOICE: MessageId = MessageId("str_0db6_2163");
pub const RACE_BET: MessageId = MessageId("str_0db6_2175");
pub const RACE_TRACK: MessageId = MessageId("str_0db6_21b0");
pub const RACE_HORSE: MessageId = MessageId("str_0db6_21e2");
pub const RACE_LAP: MessageId = MessageId("str_0db6_21e6");
pub const RACE_NEXT_LAP: MessageId = MessageId("str_0db6_21ec");
pub const RACE_MISHAP: MessageId = MessageId("str_0db6_220c");
pub const RACE_WINNER: MessageId = MessageId("str_0db6_2214");
pub const HORSE_MISHAPS: [MessageId; 3] = [MessageId("ds_030e"), MessageId("ds_0322"), MessageId("ds_0336")];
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

pub const CASINO_TITLE: MessageId = MessageId("str_0db6_3204");
pub const CASINO_MENU: MessageId = MessageId("str_0db6_320b");
pub const SLOT_TITLE: MessageId = MessageId("str_0db6_325b");
pub const SLOT_TABLE: [MessageId; 4] =
    [MessageId("str_0db6_3269"), MessageId("str_0db6_328e"), MessageId("str_0db6_32a8"), MessageId("str_0db6_32c2")];
pub const REEL_FRAME: [MessageId; 4] =
    [MessageId("str_0db6_32dc"), MessageId("str_0db6_32e6"), MessageId("str_0db6_32f0"), MessageId("str_0db6_32fa")];
pub const REEL_BLANK: MessageId = MessageId("str_0db6_2a89");
pub const SPARKLE: MessageId = MessageId("str_0db6_2b51");
pub const BET_PROMPT: MessageId = MessageId("str_0db6_2d74");
pub const BALANCE: MessageId = MessageId("str_0db6_2ee9");
pub const SLOT_LOSS: MessageId = MessageId("str_0db6_3304");
pub const SLOT_WIN: MessageId = MessageId("str_0db6_3312");
pub const ROULETTE_TITLE: MessageId = MessageId("str_0db6_3321");
pub const ROULETTE_HELP: [MessageId; 5] = [
    MessageId("str_0db6_3329"),
    MessageId("str_0db6_3352"),
    MessageId("str_0db6_337b"),
    MessageId("str_0db6_3391"),
    MessageId("str_0db6_339d"),
];
pub const ROULETTE_CLEAR: MessageId = MessageId("str_0db6_33c2");
pub const ROULETTE_ASK: MessageId = MessageId("str_0db6_33e5");
pub const COLOUR_ECHO: MessageId = MessageId("str_0db6_3414");
pub const PARITY_ECHO: MessageId = MessageId("str_0db6_344c");
pub const EVEN: MessageId = MessageId("str_0db6_3453");
pub const ODD: MessageId = MessageId("str_0db6_3458");
pub const RED: MessageId = MessageId("str_0db6_343d");
pub const BLACK: MessageId = MessageId("str_0db6_3445");
pub const NUMBER_PROMPT: MessageId = MessageId("str_0db6_345f");

pub const MARKET_TITLE: MessageId = MessageId("str_0000_284c");
pub const MARKET_HEADING: MessageId = MessageId("str_0000_2852");
pub const MARKET_UNDERLINE: MessageId = MessageId("str_0000_287b");
pub const MARKET_DOT: MessageId = MessageId("str_0000_28a8");
pub const MARKET_BAR: MessageId = MessageId("str_0000_28ab");
pub const MARKET_ROOMS: MessageId = MessageId("str_0000_28b3");
pub const MARKET_HELP: MessageId = MessageId("str_0000_28bc");
pub const SECRETARY_TITLE: MessageId = MessageId("str_0000_50dd");
pub const SECRETARY_RULE: MessageId = MessageId("str_0000_5221");
pub const SECRETARY_HEADER: MessageId = MessageId("str_0000_524f");
pub const SECRETARY_OIL: MessageId = MessageId("str_0000_5284");
pub const SECRETARY_LAND: MessageId = MessageId("str_0000_528c");
pub const PAUSE_TITLE: MessageId = MessageId("str_0000_5796");
pub const PAUSE_TEXT: MessageId = MessageId("str_0000_57ac");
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
pub const AUTHOR_BOX_ROWS: u8 = AUTHOR_LINES.len() as u8 + 1;
pub const ADVERT_TITLE: MessageId = MessageId("str_0db6_5c91");
pub const ADVERT_MORE_TITLE: MessageId = MessageId("str_0db6_6045");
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
pub const ADVERT_CONTACT: MessageId = MessageId("str_0db6_6014");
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

pub const EXCHANGE_TITLE: MessageId = MessageId("str_0000_31da");
pub const EXCHANGE_ROW_LEAD: MessageId = MessageId("str_0000_31e0");
pub const EXCHANGE_UNDERLINE: MessageId = MessageId("str_0000_31e3");
pub const EXCHANGE_LAND: MessageId = MessageId("str_0000_3218");
pub const EXCHANGE_ACRE: MessageId = MessageId("str_0000_3227");
pub const EXCHANGE_OIL: MessageId = MessageId("str_0000_322f");
pub const EXCHANGE_BARREL: MessageId = MessageId("str_0000_323e");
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarketRow {
    pub car_price: String,
    pub house_price: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarketColumn {
    Cars,
    Houses,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaceLane {
    pub horse: MessageId,
    pub odds: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    pub day: u16,
    pub month: u16,
    pub year: u16,
    pub weekday: u8,
    pub weekday_colour: u8,
    pub blank_rows: bool,
    pub stats: Vec<Line>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreLine {
    pub name: Line,
    pub grobl: MoneyText,
    pub land: MoneyText,
    pub oil: MoneyText,
    pub time: String,
    pub date: String,
    pub score: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    Text(Line),
    IntroBox { i: u8, title: Line },
    IntroBanner(u8),
    IntroLetter { letter: u8, lit: bool },
    IntroBoxClose(u8),
    MessageBox { title: Line, text: Line },
    MainScreen,
    MainScreenRestore,
    Panel(Panel),
    ChartLabel { row: u8, label: String },
    ChartMonths,
    ChartBar { month: u8, height: i32 },
    BankTable { lent: Vec<String>, credit: Vec<String> },
    SaveScreen,
    RestoreScreen,
    RestoreScreenCells,
    ColorMusic,
    MusicColours { colour: u8, spots: Vec<(u8, u8)> },
    TextBackground(u8),
    LineAgain,
    HighScores { year: u16, rows: Vec<ScoreLine>, highlight: Option<u8> },
    HighScoresClose,
    Phone { surname: MessageId, number: [u8; 7] },
    PhoneKey { digit: u8, lit: bool },
    PhoneTyped { place: u8, key: char },
    WrongNumber,
    ToggleNote { text: MessageId },
    ToggleNoteEnd,
    Racetrack { lanes: Vec<RaceLane> },
    RaceChoice { horse: MessageId },
    RaceBetPrompt,
    RaceTrack,
    RaceMarker { lane: u8, col: u8 },
    RaceLap { lane: u8, lap: u8 },
    RaceNextLap { horse: MessageId },
    RaceMishap { horse: MessageId, mishap: MessageId },
    RaceWinner { horse: MessageId },
    Casino,
    CasinoFill,
    SlotMachine,
    Reels([u8; 3]),
    SpinLamps { lamp: u8, previous: u8, sparkles: [(u8, u8); 3] },
    BetPrompt,
    Balance(Line),
    SlotLoss,
    SlotWin(Line),
    RouletteBoard,
    RouletteCell(u8),
    RouletteAsk,
    RouletteEcho(MessageId),
    RouletteColour { black: bool },
    Market { rows: Vec<MarketRow> },
    MarketCell { column: MarketColumn, item: u8, lit: bool },
    Exchange { land: Vec<i32>, oil: Vec<i32>, land_price: i32, oil_price: i32 },
    Property { house: Option<(u8, Param)>, car: Option<(u8, Param)>, land: Param, oil: Param },
    RouletteNumberPrompt,
    Secretary { reminders: Vec<Line>, oil: [Param; 3], land: [Param; 3] },
    PauseBegin,
    Pause { secs: u16 },
    PauseEnd,
    AuthorBox { bottom: u8 },
    AuthorBoxOff,
    ToolkitAdvert,
    ToolkitAdvertMore,
}

impl View {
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
            View::SaveScreen | View::RestoreScreen | View::RestoreScreenCells | View::LineAgain | View::HighScoresClose => vec![],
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
                ids.extend(rows.iter().flat_map(|r| r.name.ids()));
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

pub fn magnitude_index(x: &MoneyText) -> Option<usize> {
    match x.magnitude() {
        Magnitude::Million => Some(0),
        Magnitude::Billion => Some(1),
        Magnitude::Trillion => Some(2),
        Magnitude::Units { .. } | Magnitude::Exponent => None,
    }
}

pub trait Presenter {
    fn show(&mut self, view: View);
}
