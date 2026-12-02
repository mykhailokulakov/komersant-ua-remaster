//! UC7: the month end and the year end, `MonthEnd` (0000:020E), which the tick calls at step 4.5 (`spec/turn-calendar.md` rules 14
//! to 17; `bank.md` 13 to 15; `market.md` 11, 15; `exchange.md` 20, 23, 26 to 30; `intro-credits.md` 12; `high-scores.md` 9, 12,
//! 15, 16.2). A box is a `View::MessageBox` and ends with the key it reads.
//! `Delay`s go through `Clock::sleep` and tones through `Speaker` (`spec/departures.md`, Sound and Delays).
use crate::bankruptcy::{message_box, money, next_player_box, show_box, Ports};
use crate::daily_events::detective_name;
use crate::high_scores::{insert_high_score, save_table, show_high_scores};
use crate::main_screen::{GameError, GameState, MonthEndOutcome, MonthEndStep};
use crate::ports::{wait_for_key, HighScoreRepository, Line, Note, Param, View};
use crate::sound::{play_tune, Step};
use alloc::format;
use alloc::vec;
use domain::bank::halve_borrow_count;
use domain::calendar::{close_year, finish_month, start_year, NextTurn};
use domain::high_scores::ScoreTable;
use domain::real48::{Real48, Real48Error};
use domain::real48_text::str_real;
use domain::taxes::{self, charge_month_end, Bill};
use core::cmp::Ordering;

/// The month-end beep's `Delay(100)` (0000:10AB-10AF) and each of the eleven year-end tones' (0000:0B3D-0B41).
const TONE_MS: u32 = 100;
const YEAR_TONES: u16 = 11;
/// A chart bar's `Delay(80)` and `Delay(50)`, with sound on or off: only `Crt.Sound` is gated (0AB6:172E-1733, 0AB6:1782, 0AB6:1790).
const BAR_TONE_MS: u32 = 80;
const BAR_PAUSE_MS: u32 = 50;
/// The 1999 tune (0AB6:1991-19DF).
const TUNE_1999: [Step; 7] =
    [Step::Note(1, 5, 2), Step::Pause(50), Step::Note(1, 5, 2), Step::Pause(50), Step::Note(1, 5, 2), Step::Pause(50), Step::Note(1, 1, 8)];
/// The chart bar's tone: `Round(h / 12.0 * note_freq[4] + 1.0)` (0AB6:1744-1777), `note_freq[4]` at DS:1C66.
const TWELVE: (u16, u16, u16) = (0x84, 0, 0x4000);
const NOTE_FREQ_4: [u8; 6] = [0x89, 0x16, 0x86, 0x12, 0xD0, 0x02];
/// The local string of the chart's `Write(x:3:0)`.
const TEXT_MAX: u8 = 80;

/// The real month-end step, which loads each year's table through `scores` into `GameState::high_scores`.
pub struct MonthEnd<'a> {
    pub scores: &'a dyn HighScoreRepository,
}

impl<'a> MonthEnd<'a> {
    pub fn new(scores: &'a dyn HighScoreRepository) -> Self {
        MonthEnd { scores }
    }
}

impl MonthEndStep for MonthEnd<'_> {
    fn run(&mut self, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        p.log.note(Note::MonthEnd);
        charge(g, p)?;
        g.calendar.start_next_month(); // orig: 0000:0933-0950
        g.exchange.closed = false; // orig: 0000:0939; the closing reason stays (`exchange.md` F-2)
        g.borrow_count = halve_borrow_count(g.borrow_count); // orig: 0000:0953-0965
        if g.calendar.date.month == 13 && self.end_year(g, p)? == MonthEndOutcome::GameOver {
            return Ok(MonthEndOutcome::GameOver); // orig: 0000:0968-0B4A
        }
        let i = current(g);
        let month = g.calendar.date.month;
        finish_month(&mut g.start, &mut g.accounts[i], i, month, p.random)?; // orig: 0000:0B4C-1099
        beep(p, u16::from(month) * 100); // orig: 0000:109D-10B4, not gated by `sound_on`
        Ok(MonthEndOutcome::PlayOn)
    }
}

impl MonthEnd<'_> {
    /// Rule 16, the year end of the current player.
    fn end_year(&mut self, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        p.log.note(Note::YearEnd);
        new_year_screen(g, p)?; // orig: 0000:0972
        let i = current(g);
        if g.calendar.year_number > 0 {
            g.calendar.add_year_play_time(i, now(p)); // orig: 0000:0977-09B9
            insert_high_score(g, i, p.clock.now())?; // orig: 0000:09BD
            show_high_scores(p, g, g.calendar.year_number.wrapping_sub(1))?; // orig: 0000:09C9
            save_table(self.scores, g); // orig: 0000:09D9-0A54
        }
        let now = now(p);
        let turn = close_year(&mut g.calendar, &mut g.turns, &g.start.players, now);
        // The current player ends this year, so is not out: `player_out` is set only by the quit (0000:5C86) and a bankruptcy
        // (0DB6:5444), and each moves the turn on at once. So `NextPlayer` cannot find every player out here (rule 18.1); if it
        // ever did, it shows its box and halts (0DB6:14E8-1500), and the game ends as after a bankruptcy.
        next_player_box(p, turn, &g.names, g.turns.current); // orig: 0DB6:14E8-14F6, 0DB6:1543-157A
        if turn == NextTurn::GameOver {
            return Ok(MonthEndOutcome::GameOver);
        }
        start_year(&mut g.calendar, &mut g.turns); // orig: 0000:0ACC-0B07
        // Rule 16.1 (KOM-134): a refused file is shown as the empty table.
        g.high_scores.table = self.scores.load(g.calendar.year_number.wrapping_sub(1)).unwrap_or_else(|_| ScoreTable::empty()); // orig: 0000:0B0A-0B11
        if g.sound_on {
            // orig: 0000:0B16-0B4A; no `NoSound` follows, so the last tone runs on to the month-end beep's
            for i in 1..=YEAR_TONES {
                p.speaker.sound((13 - i) * 100);
                p.clock.sleep(TONE_MS);
            }
        }
        Ok(MonthEndOutcome::PlayOn)
    }
}

/// `taxes.md` rules 1 to 10 for the current player, one `MessageBox` per bill, from the player's detective cells (`mafia.md` M7).
fn charge(g: &mut GameState, p: &mut Ports) -> Result<(), Real48Error> {
    let i = current(g);
    let s = &g.events.mafia;
    let m = taxes::MonthEnd {
        month_number: g.calendar.month_number,
        month: g.calendar.date.month,
        detective_hired: u8::from(s.detective_hired[i]),
        detective_fee_due: s.detective_fee_due[i],
    };
    let pick = s.hired_detective[i];
    let Ports { presenter, input, clock, random, speaker, .. } = p;
    charge_month_end(&mut g.start, i, &mut g.turns.money_snapshot, m, *random, &mut |bill| {
        let (title, text) = bill_box(bill, pick)?;
        show_box(*presenter, *input, *clock, *speaker, title, text); // orig: 0000:031A, 03CB, 0478, 07A3, 08E1
        Ok(())
    })
}

/// The title and text of a bill's box (`taxes.md` Screens), the amount through `FormatMoney`. The fee's title is
/// `hired_detective_name[p]` (0000:02CA-02DC), the name of detective `pick`.
fn bill_box(bill: Bill, pick: u8) -> Result<(Line, Line), Real48Error> {
    let (title, text, amount) = match bill {
        Bill::DetectiveFee(x) => (Line::of(detective_name(pick), vec![]), "str_0000_0189", x),
        Bill::IncomeTax(x) => (Line::msg("str_0000_01a3"), "str_0000_01b7", x),
        Bill::MafiaShare(x) => (Line::msg("str_0000_01cf"), "str_0000_01d5", x),
        Bill::House(x) => (Line::msg("str_0000_01dd"), "str_0000_01e9", x),
        Bill::Land(x) => (Line::msg("str_0000_01f4"), "str_0000_01e9", x),
    };
    Ok((title, Line::with(text, vec![money(amount, true)?])))
}

/// `NewYearScreen` (0AB6:191C, `intro-credits.md` rule 12): the oil and land charts, then in 1999 the tune and the box «Вперед» with
/// `play_time_origin += 2`, otherwise the box «С Новым <year + 1> Годом!».
pub fn new_year_screen(g: &mut GameState, p: &mut Ports) -> Result<(), Real48Error> {
    let year = g.calendar.date.year;
    price_chart(&g.start.history.oil, "str_0ab6_18d3", year, g.sound_on, p)?; // orig: 0AB6:194F
    price_chart(&g.start.history.land, "str_0ab6_18d9", year, g.sound_on, p)?; // orig: 0AB6:1962
    if year == 1999 {
        if g.sound_on {
            play_tune(p, &TUNE_1999); // orig: 0AB6:1991-19DF
        }
        message_box(p, Line::msg("str_0ab6_18df"), Line::msg("str_0ab6_18e6")); // orig: 0AB6:19E4-19F3
        g.calendar.play_time_origin += 2; // orig: 0AB6:19F6-1A05
    } else {
        let year_text = Param::Text(format!("{:4}", u32::from(year) + 1)); // orig: 0AB6:1965-197A
        let text = Line::with("str_0ab6_190b", vec![year_text]).then(Line::msg("str_0ab6_1914"));
        message_box(p, Line::msg("str_0ab6_1902"), text);
    }
    p.presenter.show(View::MainScreenRestore); // orig: 0AB6:1A3C-1A50
    Ok(())
}

/// The chart's scale (`exchange.md` rule 28): the lowest and highest of the twelve prices, `k = 13.0 / (max - min)` and
/// `step = (max - min) / 13.0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChartScale {
    pub min: Real48,
    pub k: Real48,
    pub step: Real48,
}

impl ChartScale {
    /// Equal prices divide by zero, the original's runtime error 200 (`exchange.md` F-4).
    pub fn of(prices: &[Real48; 12]) -> Result<ChartScale, Real48Error> {
        let mut min = Real48::from_regs(0x9F, 0x2800, 0x6E6B); // 2000000000.0, orig: 0AB6:13E3-1401
        let mut max = Real48::ZERO;
        for &x in prices {
            if x.cmp(min) == Ordering::Less {
                min = x; // orig: 0AB6:1436-145D
            }
            if x.cmp(max) == Ordering::Greater {
                max = x; // orig: 0AB6:1485-14AC
            }
        }
        let thirteen = Real48::from_regs(0x84, 0, 0x5000);
        let k = thirteen.div(max.sub(min)?)?; // orig: 0AB6:14BA-14EA
        let step = max.sub(min)?.div(thirteen)?; // orig: 0AB6:14F6-1520
        Ok(ChartScale { min, k, step })
    }

    /// `(price - min) * k`, which `Round` + 1 makes the bar height of 1 to 14 rows (0AB6:1546-1576).
    pub fn scaled(&self, price: Real48) -> Result<Real48, Real48Error> {
        price.sub(self.min)?.mul(self.k)
    }

    /// The y label of screen row `row` (odd, 3 to 15): `(15 - row) * step + min` (0AB6:1679-16A3).
    pub fn label(&self, row: u8) -> Result<Real48, Real48Error> {
        Real48::from_i32(15 - i32::from(row)).mul(self.step)?.add(self.min)
    }
}

/// The price chart (0AB6:1327, `exchange.md` rules 27 to 30) of one history, then its key (`ReadKeyExt`, 0AB6:18C5). Each bar is
/// drawn after its two delays (0AB6:1782-18BB).
fn price_chart(prices: &[Real48; 12], name: &'static str, year: u16, sound_on: bool, p: &mut Ports) -> Result<(), Real48Error> {
    let scale = ChartScale::of(prices)?;
    p.presenter.show(View::Text(Line::msg("str_0ab6_12e1")));
    // the pieces before the year are the field the presenter right-aligns in 40 columns (`Write(s:40)`, 0AB6:137B-13DE)
    let field = Line::msg("str_0ab6_12f4").then(Line::msg(name)).then(Line::msg("str_0ab6_1306"));
    let heading = field.then(Line::param(Param::Int(i64::from(year)))).then(Line::msg("str_0ab6_130a"));
    p.presenter.show(View::Text(heading));
    for row in (3..=15u8).step_by(2) {
        let label = str_real(scale.label(row)?, 3, 0, TEXT_MAX)?;
        p.presenter.show(View::ChartLabel { row, label }); // orig: 0AB6:1651-16D9
    }
    p.presenter.show(View::ChartMonths); // orig: 0AB6:16E4-171B
    for (month, &price) in (1..=12u8).zip(prices) {
        let height = scale.scaled(price)?.round()?.wrapping_add(1); // orig: 0AB6:1571-1576
        if sound_on {
            p.speaker.sound(bar_hz(height)?); // orig: 0AB6:172E-177D
        }
        p.clock.sleep(BAR_TONE_MS); // orig: 0AB6:1782
        p.speaker.no_sound(); // orig: 0AB6:178B
        p.clock.sleep(BAR_PAUSE_MS); // orig: 0AB6:1790
        p.presenter.show(View::ChartBar { month, height }); // orig: 0AB6:179C-18BB
    }
    wait_for_key(p.input);
    Ok(())
}

/// The tone of a bar `height` rows high.
pub fn bar_hz(height: i32) -> Result<u16, Real48Error> {
    let (ax, bx, dx) = TWELVE;
    let x = Real48::from_i32(height).div(Real48::from_regs(ax, bx, dx))?.mul(Real48::from_bytes(NOTE_FREQ_4))?;
    Ok(x.add(Real48::from_i32(1))?.round()? as u16)
}

/// `Sound(hz)`, `Delay(100)`, `NoSound`.
fn beep(p: &mut Ports, hz: u16) {
    p.speaker.sound(hz);
    p.clock.sleep(TONE_MS);
    p.speaker.no_sound();
}

fn current(g: &GameState) -> usize {
    usize::from(g.turns.current) - 1
}

/// The second of the day of `GetTime`, as `ElapsedPlaySeconds` and rule 16.3 read it.
fn now(p: &Ports) -> i32 {
    p.clock.now().second_of_day() as i32
}

/// KOM-136 r1 QUAL 4: each bill kind's box ids (`taxes.md` § Screens); `app/tests/month_end.rs` shows the fee's box through `MonthEnd::run`.
#[cfg(test)]
mod tests {
    use super::*;
    use domain::money::format_money;

    fn check(bill: Bill, title: Line, text: &'static str) {
        let x = Real48::from_i32(7);
        let (t, b) = bill_box(bill, 2).unwrap();
        assert_eq!(t, title);
        assert_eq!(b, Line::with(text, vec![Param::Money(format_money(x, true).unwrap())]));
    }

    #[test]
    fn mafia_share_box() {
        check(Bill::MafiaShare(Real48::from_i32(7)), Line::msg("str_0000_01cf"), "str_0000_01d5"); // «Мафия», «Должок»
    }

    #[test]
    fn house_bill_box() {
        check(Bill::House(Real48::from_i32(7)), Line::msg("str_0000_01dd"), "str_0000_01e9"); // «Счет за дом», «Вы должны»
    }

    #[test]
    fn land_bill_box() {
        check(Bill::Land(Real48::from_i32(7)), Line::msg("str_0000_01f4"), "str_0000_01e9"); // «Счет за землю», «Вы должны»
    }

    #[test]
    fn detective_fee_box() {
        // the hired detective's name (taxes.md rule 3), here pick 2 «Коммисар Катани»; «С Вас за прошлый месяц -»
        check(Bill::DetectiveFee(Real48::from_i32(7)), Line::with("ds_05a9", vec![]), "str_0000_0189");
    }
}
