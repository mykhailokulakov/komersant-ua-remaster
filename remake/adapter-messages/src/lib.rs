//! `Messages` from `spec/catalogue/*.tsv`, embedded at build time (docs/architecture.md section 6).
use app::ports::{MessageError, MessageId, Messages, Param, MONEY_ENDING};
use domain::money::{Magnitude, MoneyText};
use std::collections::HashMap;

const PARTS: [(&str, &str); 4] = [
    ("part1.tsv", include_str!("../../../spec/catalogue/part1.tsv")),
    ("part2.tsv", include_str!("../../../spec/catalogue/part2.tsv")),
    ("part3.tsv", include_str!("../../../spec/catalogue/part3.tsv")),
    // the remake's own text, for departures (R42 addendum 2)
    ("remake.tsv", include_str!("../../../spec/catalogue/remake.tsv")),
];

/// A malformed catalogue row: file, line and what is wrong.
#[derive(Debug, PartialEq, Eq)]
pub struct LoadError(pub String);

/// The Ukrainian texts, by catalogue id.
pub struct MessagesUk {
    uk: HashMap<String, String>,
}

impl MessagesUk {
    /// The embedded catalogue.
    pub fn new() -> Result<Self, LoadError> {
        Self::from_parts(&PARTS)
    }

    pub fn from_parts(parts: &[(&str, &str)]) -> Result<Self, LoadError> {
        let mut uk = HashMap::new();
        for (file, text) in parts {
            let err = |line: usize, what: &str| LoadError(format!("{file}:{line}: {what}"));
            let mut lines = text.lines();
            if lines.next() != Some(HEADER) {
                return Err(err(1, "missing or wrong header row"));
            }
            for (n, l) in lines.enumerate() {
                let line = n + 2;
                let f: Vec<&str> = l.split('\t').collect();
                if f.len() != 6 {
                    return Err(err(line, &format!("row has {} fields, want 6", f.len())));
                }
                let (id, text) = (unescape(f[0]), unescape(f[3]));
                let (id, text) = id.and_then(|i| text.map(|t| (i, t))).map_err(|m| err(line, &m))?;
                if uk.insert(id, text).is_some() {
                    return Err(err(line, &format!("duplicate id {}", f[0])));
                }
            }
        }
        // text() indexes these rows for MONEY_ENDING and Param::Money: their absence is a load error, not a later panic
        if let Some(id) = ENDINGS.iter().chain(&MONEY_WORDS).find(|id| !uk.contains_key(**id)) {
            return Err(LoadError(format!("missing money row {id}")));
        }
        Ok(Self { uk })
    }

    pub fn len(&self) -> usize {
        self.uk.len()
    }

    pub fn is_empty(&self) -> bool {
        self.uk.is_empty()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.uk.contains_key(id)
    }
}

const HEADER: &str = "id\taddr\tru\tuk\tcontext\tspeaker";
/// Row ids of the three money endings (`str_0db6_0ad2`, `0ad5`, `0ad8`).
const ENDINGS: [&str; 3] = ["str_0db6_0ad2", "str_0db6_0ad5", "str_0db6_0ad8"];

/// `FormatMoney`'s other rows (0DB6:0AFB-0B16): « грив», the short unit « гривень», « млн», « млрд», « трлн».
const MONEY_WORDS: [&str; 5] = ["str_0db6_0afb", "str_0db6_0b02", "str_0db6_0b0b", "str_0db6_0b10", "str_0db6_0b16"];

/// The catalogue's cell escapes: `\\ \t \n \r \xHH` (two hex digits). Anything else is an error.
fn unescape(s: &str) -> Result<String, String> {
    let c: Vec<char> = s.chars().collect();
    let (mut o, mut i) = (String::new(), 0);
    while i < c.len() {
        if c[i] != '\\' {
            o.push(c[i]);
            i += 1;
            continue;
        }
        let (ch, used) = match c.get(i + 1) {
            Some('x') => match c.get(i + 2..i + 4) {
                Some(h) if h.iter().all(char::is_ascii_hexdigit) => {
                    (u8::from_str_radix(&h.iter().collect::<String>(), 16).unwrap() as char, 4)
                }
                _ => return Err(format!("bad \\x escape in {s:?}")),
            },
            Some('t') => ('\t', 2),
            Some('n') => ('\n', 2),
            Some('r') => ('\r', 2),
            Some('\\') => ('\\', 2),
            Some(x) => return Err(format!("unknown escape \\{x} in {s:?}")),
            None => return Err(format!("trailing backslash in {s:?}")),
        };
        o.push(ch);
        i += used;
    }
    Ok(o)
}

/// Ukrainian agreement of the money word with `n` (R27): 1 gives "ня " (index 0), 2-4 "ні " (1), the rest
/// "ень" (2, R68); the last two digits decide, so 11-14 are "ень".
pub fn money_ending_index(n: i64) -> usize {
    let n = n.unsigned_abs();
    match (n % 100, n % 10) {
        (11..=14, _) => 2,
        (_, 1) => 0,
        (_, 2..=4) => 1,
        _ => 2,
    }
}

impl MessagesUk {
    /// `spec/bank.md` rule 24: the number, then « млн»/« млрд»/« трлн», then with the unit flag « грив» plus the ending
    /// of the printed integer below 1.0E6 (R27), else the short unit.
    fn money(&self, m: &MoneyText) -> String {
        let row = |id: &str| self.uk[id].as_str();
        let [grobl, short, mln, mlrd, trln] = MONEY_WORDS;
        let mut out = String::from(m.number());
        match m.magnitude() {
            Magnitude::Million => out.push_str(row(mln)),
            Magnitude::Billion => out.push_str(row(mlrd)),
            Magnitude::Trillion => out.push_str(row(trln)),
            Magnitude::Units { .. } | Magnitude::Exponent => {}
        }
        if m.unit() {
            match m.magnitude() {
                Magnitude::Units { printed } => {
                    out.push_str(row(grobl));
                    out.push_str(row(ENDINGS[money_ending_index(i64::from(printed))]));
                }
                _ => out.push_str(row(short)),
            }
        }
        out
    }
}

impl Messages for MessagesUk {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        let unknown = || MessageError::UnknownId(id);
        if let (MONEY_ENDING, [Param::Int(n)]) = (id, params) {
            return Ok(self.uk[ENDINGS[money_ending_index(*n)]].clone());
        }
        let mut out = self.uk.get(id.0).ok_or_else(unknown)?.clone();
        for p in params {
            out.push_str(&self.param(p)?);
        }
        Ok(out)
    }

    fn param(&self, p: &Param) -> Result<String, MessageError> {
        Ok(match p {
            Param::Int(i) => i.to_string(),
            Param::Text(t) => t.clone(),
            Param::Money(m) => self.money(m),
        })
    }
}
