use app::ports::presenter::BLANK_ROW;
use app::ports::{Line, MessageError, MessageId, Messages, Panel, Piece, MONTH_NAMES, WEEKDAY_NAMES};

#[derive(Debug, PartialEq, Eq)]
pub struct PanelText {
    pub date: String,
    pub weekday: String,
    pub blank_rows: Vec<String>,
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

const COLUMNS: [(usize, usize); 11] =
    [(15, 0), (15, 0), (15, 0), (15, 0), (0, 0), (14, 0), (16, 0), (19, 6), (19, 6), (19, 6), (19, 6)];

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
