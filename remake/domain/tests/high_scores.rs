//! UC6: `ComputeScore` (0DB6:1B34), `spec/high-scores.md` rules 1 to 6 (= `spec/bank.md` rule 19). Expected bytes and scores come
//! from the original routines run by `remake/domain/tests/gen/rtl_emu.py`'s interpreter, chained in the listing's order (PR-106).
use domain::bank::Accounts;
use domain::high_scores::{compute_score, format_hms, highlighted, today_string, zero_pad2, ScoreRow, ScoreTable};
use domain::market::Market;
use domain::real48::Real48;
use domain::start::Player;

fn int(n: i32) -> Real48 {
    Real48::from_i32(n)
}

/// The values of the seed-12345678h start (checklist S1): 43375 money, 84 acres, 177 barrels, car 5 (46029), 1 room (6676),
/// land price 230, oil price 16.
fn start() -> (Player, Market) {
    let player = Player { money: int(43375), land: int(84), oil: int(177), car: 5, house_rooms: 1, ..Player::default() };
    let market = Market { car_value: int(46029), house_value: int(6676), land_price: int(230), oil_price: int(16), ..Market::default() };
    (player, market)
}

/// Rules 1 to 4 on the start values: play time 0 becomes 800; BC is 84 2e 60 a5 8b 72, the value the stand recorded at
/// DS:44DA after the first tick (`spec/stand/runs/bank-seed-78563412-aligned/expect.tsv`); the score is 206.
#[test]
fn start_values_give_the_recorded_bc() {
    let (mut p, m) = start();
    let mut t = 0;
    assert_eq!(compute_score(&mut p, &Accounts::default(), &m, &mut t, 0).unwrap(), 206);
    assert_eq!((p.rating.to_bytes(), t), ([0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72], 800));
}

/// Rules 2 and 4 with money lent and owed, year 1 and 1400 s: owed to you adds, you owe subtracts, `t / (year_number + 1)`.
#[test]
fn totals_and_year_number_count() {
    let (mut p, m) = start();
    let a = Accounts { lent_total: int(12345), credit_total: int(5000), ..Accounts::default() };
    let mut t = 1400;
    assert_eq!(compute_score(&mut p, &a, &m, &mut t, 1).unwrap(), 211);
    assert_eq!((p.rating.to_bytes(), t), ([0x84, 0xea, 0x37, 0x14, 0x0e, 0x75], 1400));
}

/// Rule 1: the floor is below 370 as a signed number; 370 stays.
#[test]
fn play_time_floor_is_below_370() {
    for (before, after) in [(369, 800), (-1, 800), (0, 800), (370, 370), (5000, 5000)] {
        let (mut p, m) = start();
        let mut t = before;
        compute_score(&mut p, &Accounts::default(), &m, &mut t, 0).unwrap();
        assert_eq!(t, after, "from {before}");
    }
}

/// Rule 3: wealth below 1.0 gives BC 1.0.
#[test]
fn wealth_below_one_gives_bc_one() {
    let (mut p, mut m) = start();
    p = Player { money: int(-100000), ..p };
    m.car_value = Real48::ZERO;
    compute_score(&mut p, &Accounts::default(), &m, &mut 800, 0).unwrap();
    assert_eq!(p.rating, int(1));
}

/// Rule 4: `Ln(land + 1)` and `Ln(oil + 1)` are 0.0 for a player with none (as after a bankruptcy sale), not `Ln(0)`.
#[test]
fn no_land_and_no_oil_add_ln_1() {
    let (mut p, m) = start();
    p.land = Real48::ZERO;
    p.oil = Real48::ZERO;
    assert_eq!(compute_score(&mut p, &Accounts::default(), &m, &mut 800, 0).unwrap(), 191);
    assert_eq!(p.rating.to_bytes(), [0x84, 0x9d, 0x17, 0x7d, 0x01, 0x6a]);
}

// ---- KOM-135 F2 (R29): the one rule of name characters, shared by the name editor, the score reader and the writer ----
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

// ---- HS2 (KOM-165): the insert, the date, the time text and the highlight (rules 7, 8, 13, 14, 18) ----

/// A table whose rows score 150, 140, ..., 10, each row named by its score.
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

/// KOM-165 case 1 (rule 13): the first row scoring below the new one takes it, the rows below move down one and the old row
/// 15 is lost.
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

/// Rule 13: an equal score keeps the old row above the new one (`jae`, 0DB6:1F5D).
#[test]
fn an_equal_score_goes_below() {
    let mut t = ladder();
    assert_eq!(t.insert(new_row(140)), 3);
    assert_eq!((t.rows[1].name.as_str(), t.rows[2].name.as_str()), ("140", "new"));
}

/// Rule 13: row 15 is the last place; a score not above it changes nothing and gives rank 0.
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

/// Rule 13: the compare is unsigned, so 40000 is above 30000 (as signed words it would be below).
#[test]
fn the_score_compare_is_unsigned() {
    let mut t = ScoreTable::empty();
    t.rows[0].score = 30000;
    assert_eq!(t.insert(new_row(40000)), 1);
}

/// Rule 11: before any load the table is zero bytes: empty names and dates, zero amounts, time and score.
#[test]
fn the_zeroed_table_is_zero_bytes() {
    for row in ScoreTable::zeroed().rows {
        assert_eq!((row.name.as_str(), row.grobl, row.land, row.oil, row.time, row.score, row.date.as_str()), ("", Real48::ZERO, Real48::ZERO, Real48::ZERO, 0, 0, ""));
    }
}

/// KOM-165 case 2 (rule 18): only the last insertion's rank, and only in table `year_number - 1`. With `year_number = 0` the
/// Word `0FFFFh` matches no table, not even 255 (0DB6:4199-41AE), so F8 before the first tick highlights nothing.
#[test]
fn the_highlight_needs_the_rank_and_the_year() {
    assert!(highlighted(3, 3, 1, 2));
    assert!(!highlighted(3, 2, 1, 2));
    assert!(!highlighted(3, 3, 2, 2), "fault 4: table year_number is never highlighted");
    assert!(!highlighted(3, 3, 255, 0));
    assert!(!highlighted(0, 1, 1, 2), "rank 0: nothing was placed");
}

/// Rule 8: one digit gets a leading '0'; two or more do not.
#[test]
fn zero_pad2_pads_one_digit() {
    assert_eq!([zero_pad2(5), zero_pad2(0), zero_pad2(12), zero_pad2(105)], ["05", "00", "12", "105"]);
}

/// Rule 7: H:MM:SS with the hours zero-padded to two and not taken modulo 24 (360000 s is 100 hours).
#[test]
fn format_hms_gives_hours_minutes_seconds() {
    assert_eq!([format_hms(0), format_hms(3723), format_hms(1603), format_hms(360_059)], ["00:00:00", "01:02:03", "00:26:43", "100:00:59"]);
}

/// Rule 14: `D-MM-YY` or `DD-MM-YY`, the year from 1900 before 2000 and from 2000 after.
#[test]
fn today_string_is_day_month_year() {
    assert_eq!(today_string(1991, 9, 27), "27-09-91");
    assert_eq!(today_string(1999, 12, 31), "31-12-99");
    assert_eq!(today_string(2000, 3, 4), "4-03-00");
    assert_eq!(today_string(2026, 11, 24), "24-11-26");
}
