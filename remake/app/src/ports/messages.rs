use alloc::string::String;
use domain::money::MoneyText;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageId(pub &'static str);

pub const MONEY_ENDING: MessageId = MessageId("str_0db6_0ad2");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Param {
    Int(i64),
    Text(String),
    Money(MoneyText),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageError {
    UnknownId(MessageId),
}

pub trait Messages {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError>;
    fn param(&self, p: &Param) -> Result<String, MessageError>;
}
