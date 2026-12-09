use domain::bank::Accounts;
use domain::high_scores::{compute_score, format_hms, highlighted, title_year, today_string, zero_pad2, ScoreRow, ScoreTable};
use domain::market::Market;
use domain::real48::Real48;
use domain::start::Player;

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

fn start() -> (Player, Market) {
    let player = Player { money: int(43375), land: int(84), oil: int(177), car: 5, house_rooms: 1, ..Player::default() };
    let market = Market { car_value: int(46029), house_value: int(6676), land_price: int(230), oil_price: int(16), ..Market::default() };
    (player, market)
}

#[test]
fn start_values_give_the_recorded_bc() {
    let (mut p, m) = start();
    let mut t = 0;
    assert_eq!(compute_score(&mut p, &Accounts::default(), &m, &mut t, 0).unwrap(), 206);
    assert_eq!((p.rating.to_bytes(), t), ([0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72], 800));
}

#[test]
fn totals_and_year_number_count() {
    let (mut p, m) = start();
    let a = Accounts { lent_total: int(12345), credit_total: int(5000), ..Accounts::default() };
    let mut t = 1400;
    assert_eq!(compute_score(&mut p, &a, &m, &mut t, 1).unwrap(), 211);
    assert_eq!((p.rating.to_bytes(), t), ([0x84, 0xea, 0x37, 0x14, 0x0e, 0x75], 1400));
}

#[test]
fn play_time_floor_is_below_370() {
    for (before, after) in [(369, 800), (-1, 800), (0, 800), (370, 370), (5000, 5000)] {
        let (mut p, m) = start();
        let mut t = before;
        compute_score(&mut p, &Accounts::default(), &m, &mut t, 0).unwrap();
        assert_eq!(t, after, "from {before}");
    }
}

#[test]
fn wealth_below_one_gives_bc_one() {
    let (mut p, mut m) = start();
    p = Player { money: int(-100000), ..p };
    m.car_value = Real48::ZERO;
    compute_score(&mut p, &Accounts::default(), &m, &mut 800, 0).unwrap();
    assert_eq!(p.rating, int(1));
}

#[test]
fn no_land_and_no_oil_add_ln_1() {
    let (mut p, m) = start();
    p.land = Real48::ZERO;
    p.oil = Real48::ZERO;
    assert_eq!(compute_score(&mut p, &Accounts::default(), &m, &mut 800, 0).unwrap(), 191);
    assert_eq!(p.rating.to_bytes(), [0x84, 0x9d, 0x17, 0x7d, 0x01, 0x6a]);
}

use domain::high_scores::{is_name_char, is_stored_name};

#[test]
fn control_format_wide_and_symbol_characters_are_not_name_characters() {
    let refused = [
        ('\u{0}', "C0"),
        ('\u{1f}', "C0"),
        ('\u{7f}', "DEL"),
        ('\u{85}', "C1"),
        ('\u{202e}', "bidi override RLO"),
        ('\u{2066}', "bidi isolate LRI"),
        ('\u{200f}', "right-to-left mark"),
        ('\u{200b}', "zero-width space"),
        ('\u{2060}', "word joiner"),
        ('\u{2063}', "invisible separator"),
        ('\u{feff}', "BOM"),
        ('\u{ad}', "soft hyphen (Cf)"),
        ('\u{3000}', "ideographic space"),
        ('\u{a0}', "no-break space"),
        ('中', "wide letter (CJK)"),
        ('가', "wide letter (Hangul)"),
        ('Ａ', "fullwidth Latin letter"),
        ('١', "Arabic-Indic digit"),
        ('😀', "emoji"),
        ('€', "symbol outside ASCII"),
        ('☺', "CP866 glyph"),
        ('\u{301}', "combining acute"),
    ];
    for (c, what) in refused {
        assert!(!is_name_char(c), "{what} U+{:04X} is a name character", c as u32);
    }
}

#[test]
fn ukrainian_latin_greek_letters_digits_and_ascii_signs_are_name_characters() {
    let names = ["Іван", "Ґанок", "Мар’яна", "Марʼяна", "Мар'яна", "Їжак Єва", "ЩЬЮЯ щьюя", "Zoë-Ångström", "Ωμέγα", "R2-D2 $+<=>^`|~"];
    for name in names {
        for c in name.chars() {
            assert!(is_name_char(c), "{name:?}: U+{:04X} is not a name character", c as u32);
        }
    }
}

#[test]
fn a_stored_name_has_1_to_10_name_characters() {
    assert!(is_stored_name("Іван"));
    assert!(is_stored_name("Ґанок"));
    assert!(is_stored_name("Марʼяна"));
    assert!(is_stored_name("абвгдеєжзи"));
    assert!(!is_stored_name(""));
    assert!(!is_stored_name("абвгдеєжзий"));
    assert!(!is_stored_name("a\u{202e}b"));
    assert!(!is_stored_name("**********\u{0}"));
}


fn ladder() -> ScoreTable {
    let mut t = ScoreTable::empty();
    for (k, row) in t.rows.iter_mut().enumerate() {
        row.score = 150 - 10 * k as u16;
        row.name = row.score.to_string();
    }
    t
}

fn new_row(score: u16) -> ScoreRow {
    ScoreRow { name: "new".into(), score, ..ScoreTable::empty().rows[0].clone() }
}

fn scores(t: &ScoreTable) -> Vec<u16> {
    t.rows.iter().map(|r| r.score).collect()
}

#[test]
fn insert_takes_the_first_lower_row_and_drops_the_last() {
    let mut t = ladder();
    assert_eq!(t.insert(new_row(145)), 2);
    assert_eq!(scores(&t), [150, 145, 140, 130, 120, 110, 100, 90, 80, 70, 60, 50, 40, 30, 20]);
    assert_eq!((t.rows[1].name.as_str(), t.rows[2].name.as_str()), ("new", "140"));
    let mut t = ladder();
    assert_eq!(t.insert(new_row(1000)), 1);
    assert_eq!((t.rows[0].name.as_str(), t.rows[14].score), ("new", 20));
}

#[test]
fn an_equal_score_goes_below() {
    let mut t = ladder();
    assert_eq!(t.insert(new_row(140)), 3);
    assert_eq!((t.rows[1].name.as_str(), t.rows[2].name.as_str()), ("140", "new"));
}

#[test]
fn row_15_is_the_cut() {
    let mut t = ladder();
    assert_eq!(t.insert(new_row(15)), 15);
    assert_eq!((t.rows[13].score, t.rows[14].name.as_str()), (20, "new"));
    for score in [10, 5] {
        let mut t = ladder();
        assert_eq!(t.insert(new_row(score)), 0);
        assert_eq!(t, ladder());
    }
}

#[test]
fn the_score_compare_is_unsigned() {
    let mut t = ScoreTable::empty();
    t.rows[0].score = 30000;
    assert_eq!(t.insert(new_row(40000)), 1);
}

#[test]
fn the_zeroed_table_is_zero_bytes() {
    for row in ScoreTable::zeroed().rows {
        assert_eq!((row.name.as_str(), row.grobl, row.land, row.oil, row.time, row.score, row.date.as_str()), ("", Real48::ZERO, Real48::ZERO, Real48::ZERO, 0, 0, ""));
    }
}

#[test]
fn the_highlight_needs_the_rank_and_the_year() {
    assert!(highlighted(3, 1, 3, 1, 2));
    assert!(!highlighted(3, 1, 2, 1, 2));
    assert!(!highlighted(3, 2, 3, 2, 2), "table year_number is never highlighted");
    assert!(!highlighted(3, 255, 3, 255, 0));
    assert!(!highlighted(0, 1, 1, 1, 2), "rank 0: nothing was placed");
}

#[test]
fn a_rank_lights_only_its_own_table() {
    assert!(!highlighted(3, 1, 3, 2, 3));
    assert!(highlighted(3, 2, 3, 2, 3));
}

#[test]
fn the_title_year_of_a_table() {
    assert_eq!([title_year(0), title_year(2), title_year(254), title_year(255)], [2000, 2002, 2254, 1999]);
}

#[test]
fn zero_pad2_pads_one_digit() {
    assert_eq!([zero_pad2(5), zero_pad2(0), zero_pad2(12), zero_pad2(105)], ["05", "00", "12", "105"]);
}

#[test]
fn format_hms_gives_hours_minutes_seconds() {
    assert_eq!([format_hms(0), format_hms(3723), format_hms(1603), format_hms(360_059)], ["00:00:00", "01:02:03", "00:26:43", "100:00:59"]);
}

#[test]
fn today_string_is_day_month_year() {
    assert_eq!(today_string(1991, 9, 27), "27-09-91");
    assert_eq!(today_string(1999, 12, 31), "31-12-99");
    assert_eq!(today_string(2000, 3, 4), "4-03-00");
    assert_eq!(today_string(2026, 11, 24), "24-11-26");
}
