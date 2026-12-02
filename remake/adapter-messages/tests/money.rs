//! `Param::Money` rendered with the Ukrainian rows of `FormatMoney` (`spec/bank.md` rule 24, R27; KOM-104 test case 5).
//! Expected texts are the catalogue's uk cells (part2.tsv rows `str_0db6_0ad2`..`0b16`) joined by hand.
use adapter_messages::MessagesUk;
use app::ports::{MessageId, Messages, Param};
use domain::money::format_money;
use domain::real48::Real48;

const NEG_9001_29: [u8; 6] = [0x8e, 0xc3, 0xf5, 0x28, 0xa5, 0x8c];

fn render(x: Real48, unit: bool) -> String {
    let m = MessagesUk::new().unwrap();
    m.text(MessageId("str_0db6_4711"), &[Param::Money(format_money(x, unit).unwrap())]).unwrap()[48..].to_string()
}

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

/// Checklist S11 observed «Вы должны -  9001 Гробль»; the Ukrainian box reads the same amount, with «гривня» (R68).
#[test]
fn s11_box_reads_minus_9001_grobl() {
    let m = MessagesUk::new().unwrap();
    let owed = Param::Money(format_money(Real48::from_bytes(NEG_9001_29), true).unwrap());
    assert_eq!(m.text(MessageId("str_0db6_45db"), &[owed]).unwrap(), "Вибачте, але Ви прогоріли! Ви винні -  9001 гривня ");
}

/// R27 with the printed integer: 10.6 prints 11 and takes «ів»; 2 «і»; 1.4 prints 1 and takes «ь».
#[test]
fn ending_follows_the_printed_integer() {
    let tenth = |n| int(n).div(int(10)).unwrap();
    assert_eq!(render(tenth(106), true), "    11 гривень");
    assert_eq!(render(int(2), true), "     2 гривні ");
    assert_eq!(render(tenth(14), true), "     1 гривня ");
}

/// Without the unit flag no money word follows; the magnitude word does.
#[test]
fn magnitudes_and_the_unit_flag() {
    assert_eq!(render(int(150), false), "   150");
    assert_eq!(render(int(2_500_000), true), " 2.500 млн гривень");
    assert_eq!(render(int(2_500_000), false), " 2.500 млн");
    assert_eq!(render(int(1_000_000_000), true), " 1.000 млрд гривень");
    let e12 = int(1_000_000).mul(int(1_000_000)).unwrap();
    assert_eq!(render(e12, true), " 1.000 трлн гривень");
    let e15 = e12.mul(int(1000)).unwrap();
    assert_eq!(render(e15, true), " 1.0000E+15 гривень");
}

/// The money rows are checked at load, as the ending rows are.
#[test]
fn missing_money_word_row_is_a_load_error() {
    let rows = ["str_0db6_0ad2", "str_0db6_0ad5", "str_0db6_0ad8", "str_0db6_0afb", "str_0db6_0b02", "str_0db6_0b0b", "str_0db6_0b10"];
    let t = format!("id\taddr\tru\tuk\tcontext\tspeaker\n{}", rows.map(|i| format!("{i}\t0\tr\tu\tc\ts\n")).concat());
    let e = MessagesUk::from_parts(&[("p.tsv", &t)]).err().unwrap();
    assert!(e.0.contains("str_0db6_0b16"), "{e:?}");
}

/// KOM-169: `param` gives a parameter as `text` appends it, with no row before it: the magnitude word without the unit, the money
/// word with it, an Int as its digits.
#[test]
fn a_bare_parameter_reads_as_text_appends_it() {
    let m = MessagesUk::new().unwrap();
    let money = |x, unit| Param::Money(format_money(x, unit).unwrap());
    assert_eq!(m.param(&money(int(2_500_000), false)).unwrap(), " 2.500 млн");
    assert_eq!(m.param(&money(int(2), true)).unwrap(), "     2 гривні ");
    assert_eq!(m.param(&Param::Int(3)).unwrap(), "3");
}
