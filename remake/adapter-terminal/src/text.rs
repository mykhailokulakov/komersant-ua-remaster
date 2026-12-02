//! The text of a view model in the language of a `Messages`, before it is placed on the screen.
use app::ports::presenter::BLANK_ROW;
use app::ports::{Line, MessageError, MessageId, Messages, Panel, Piece, MONTH_NAMES, WEEKDAY_NAMES};

/// The panel's lines (`spec/turn-calendar.md` rule 8, `spec/bank.md` rule 21).
#[derive(Debug, PartialEq, Eq)]
pub struct PanelText {
    /// «Сегодня :», `day:2`, '-', the month's abbreviation, '-', `year` (0000:165C-16AF).
    pub date: String,
    /// The weekday's name, written in `Panel::weekday_colour` (0000:16BE-16EF).
    pub weekday: String,
    /// The four blank rows written over rows 3 to 6 at column 52 first, when the day divides by 7 (0000:16F4-1724).
    pub blank_rows: Vec<String>,
    /// The stat lines in screen order, each value at the original's value column.
    pub stats: Vec<String>,
}

pub fn panel(p: &Panel, messages: &dyn Messages) -> Result<PanelText, MessageError> {
    let row = |id: MessageId| messages.text(id, &[]);
    let date = format!("{}{:2}-{}-{}", row(app::ports::presenter::PANEL_DATE)?, p.day, row(MONTH_NAMES[usize::from(p.month) - 1])?, p.year);
    let blank_rows = if p.blank_rows { vec![row(BLANK_ROW)?; 4] } else { vec![] };
    Ok(PanelText {
        date,
        weekday: row(WEEKDAY_NAMES[usize::from(p.weekday) - 1])?,
        blank_rows,
        stats: p.stats.iter().zip(COLUMNS).map(|(l, c)| stat_line(l, c, messages)).collect::<Result<_, _>>()?,
    })
}

/// Each stat line's label width and value field. The right box keeps the original's label widths, which put each value at a
/// fixed column (0000:1106-117A, `screens/07.txt` of bank-seed-78563412-aligned); the underline has no value. The four rate lines
/// of the left box share one colon column and right-align their values in one field of 6: one blank after the colon, then the
/// widest the original prints there (credit up to 65535 at `:4`, BC at `:5:0`; 0000:188E-195A), ending at column 25 of the box's
/// 25 (departures, KOM-156).
const COLUMNS: [(usize, usize); 11] =
    [(15, 0), (15, 0), (15, 0), (15, 0), (0, 0), (14, 0), (16, 0), (19, 6), (19, 6), (19, 6), (19, 6)];

/// The line's label padded after it to its width, then its parameters right-aligned in the value field: a shorter label keeps
/// the value at its column, and a longer label or value is never cut.
fn stat_line(line: &Line, (width, field): (usize, usize), messages: &dyn Messages) -> Result<String, MessageError> {
    let unvalued = |p: &Piece| match p {
        Piece::Msg(id, _) => Piece::Msg(*id, vec![]),
        name => name.clone(),
    };
    let label = Line(line.0.iter().map(unvalued).collect()).text(messages)?;
    let text = line.text(messages)?;
    Ok(match text.strip_prefix(label.as_str()) {
        Some(value) => format!("{label:<width$}{value:>field$}"),
        None => text,
    })
}
