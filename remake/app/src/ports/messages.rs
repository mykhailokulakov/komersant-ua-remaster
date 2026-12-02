use alloc::string::String;
use domain::money::MoneyText;

/// The catalogue id of a text row, e.g. `MessageId("str_05d0_10e8")` (`spec/catalogue`).
/// Each use case names the ids it uses; `komersant/tests/catalogue_ids.rs` fails on an id-shaped literal the catalogue lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageId(pub &'static str);

/// The money-word ending row of `FormatMoney`. With `Param::Int(n)` the adapter returns the ending that
/// the language's number agreement gives for `n` (Ukrainian: R27); the domain passes the number only.
pub const MONEY_ENDING: MessageId = MessageId("str_0db6_0ad2");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Param {
    Int(i64),
    Text(String),
    /// A money amount (`FormatMoney`, `spec/bank.md` rule 24): the adapter appends its number, then the magnitude word
    /// and, with the unit flag, the money word, whose ending agrees with the printed integer (R27).
    Money(MoneyText),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageError {
    UnknownId(MessageId),
}

/// Id plus parameters to text, per language (docs/architecture.md section 4).
pub trait Messages {
    /// The row, then each parameter as `param` gives it: `text(id, ps)` is `text(id, [])` followed by `param(p)` for each
    /// `p` (`Line::box_text` relies on it), except `MONEY_ENDING` with a number, which is the ending alone.
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError>;
    /// One parameter as `text` appends it after a row: for a text that starts with a number (`Piece::Param`), and for a box,
    /// which prints it without its padding (`Line::box_text`).
    fn param(&self, p: &Param) -> Result<String, MessageError>;
}
