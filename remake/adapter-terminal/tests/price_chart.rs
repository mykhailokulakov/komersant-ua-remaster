//! KOM-336 (G20): the price chart's heading (0AB6:137B-13DE, `spec/exchange.md` rule 27). The original writes «Изменение цен на »
//! + name + « в » right-aligned in 40 columns, then the year and « году.»; the recorded screens (`spec/stand/runs/visits-two-78563412`
//! screens 11 and 12, row 5) put its first letter on column 22, 15 spaces into the box that starts on column 7.
use adapter_terminal::draw::Canvas;
use app::ports::{Line, MessageError, MessageId, Messages, Param, View};

/// The chart's rows as the uk catalogue holds them; any other id is `UnknownId`, as `MessagesUk` has it.
struct Rows;
impl Messages for Rows {
    fn text(&self, id: MessageId, params: &[Param]) -> Result<String, MessageError> {
        let mut out = String::from(match id.0 {
            "str_0ab6_12e1" => "Біржові відомості",
            "str_0ab6_12f4" => "Зміна цін на ",
            "str_0ab6_18d3" => "нафту",
            "str_0ab6_18d9" => "землю",
            "str_0ab6_1306" => " у ",
            "str_0ab6_130a" => " році.",
            _ => return Err(MessageError::UnknownId(id)),
        });
        for p in params {
            out.push_str(&self.param(p)?);
        }
        Ok(out)
    }
    fn param(&self, p: &Param) -> Result<String, MessageError> {
        match p {
            Param::Int(i) => Ok(i.to_string()),
            _ => panic!("Rows: the chart shows only the year, got {p:?}"),
        }
    }
}

/// «Зміна цін на нафту у » and «… землю у » are 21 columns, so the 40-column field starts them 19 columns into the box: column 26.
#[test]
fn the_heading_is_right_aligned_in_40_columns() {
    for name in ["str_0ab6_18d3", "str_0ab6_18d9"] {
        let mut c = Canvas::default();
        c.show(&View::Text(Line::msg("str_0ab6_12e1")), &Rows).unwrap();
        let heading = Line::msg("str_0ab6_12f4")
            .then(Line::msg(name))
            .then(Line::msg("str_0ab6_1306"))
            .then(Line::param(Param::Int(2000)))
            .then(Line::msg("str_0ab6_130a"));
        c.show(&View::Text(heading), &Rows).unwrap();
        let row = c.screen.row_text(5);
        let start = row.chars().position(|ch| ch == 'З').map(|i| i + 1);
        assert_eq!(start, Some(26), "{name}: row 5 is {row:?}");
        let word = Rows.text(MessageId(name), &[]).unwrap();
        assert!(row.contains(&format!("Зміна цін на {word} у 2000 році.")), "{name}: row 5 is {row:?}");
    }
}
