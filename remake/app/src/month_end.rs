use crate::bankruptcy::{finish_next_player, message_box, money, show_box, Ports};
use crate::daily_events::detective_name;
use crate::high_scores::{insert_high_score, load_if_stale, save_table, show_high_scores};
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

const TONE_MS: u32 = 100;
const YEAR_TONES: u16 = 11;
const BAR_TONE_MS: u32 = 80;
const BAR_PAUSE_MS: u32 = 50;
const TUNE_1999: [Step; 7] =
    [Step::Note(1, 5, 2), Step::Pause(50), Step::Note(1, 5, 2), Step::Pause(50), Step::Note(1, 5, 2), Step::Pause(50), Step::Note(1, 1, 8)];
const TWELVE: (u16, u16, u16) = (0x84, 0, 0x4000);
const NOTE_FREQ_4: [u8; 6] = [0x89, 0x16, 0x86, 0x12, 0xD0, 0x02];
const TEXT_MAX: u8 = 80;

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
        g.calendar.start_next_month();
        g.exchange.closed = false;
        g.borrow_count = halve_borrow_count(g.borrow_count);
        if g.calendar.date.month == 13 && self.end_year(g, p)? == MonthEndOutcome::GameOver {
            return Ok(MonthEndOutcome::GameOver);
        }
        let i = current(g);
        let month = g.calendar.date.month;
        finish_month(&mut g.start, &mut g.accounts[i], i, month, p.random)?;
        beep(p, u16::from(month) * 100);
        Ok(MonthEndOutcome::PlayOn)
    }
}

impl MonthEnd<'_> {
    fn end_year(&mut self, g: &mut GameState, p: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        p.log.note(Note::YearEnd);
        new_year_screen(g, p)?;
        let i = current(g);
        if g.calendar.year_number > 0 {
            g.calendar.add_year_play_time(i, now(p));
            load_if_stale(g, self.scores);
            insert_high_score(g, i, p.clock.now())?;
            show_high_scores(p, g, g.calendar.year_number.wrapping_sub(1))?;
            save_table(self.scores, g);
        }
        let now = now(p);
        let old = g.turns.current;
        let turn = close_year(&mut g.calendar, &mut g.turns, now);
        finish_next_player(p, turn, &g.names, &mut g.turns, &g.start.players, &mut g.start.market, old)?;
        if turn == NextTurn::GameOver {
            return Ok(MonthEndOutcome::GameOver);
        }
        start_year(&mut g.calendar, &mut g.turns);
        g.high_scores.table = self.scores.load(g.calendar.year_number.wrapping_sub(1)).unwrap_or_else(|_| ScoreTable::empty());
        if g.sound_on {
            for i in 1..=YEAR_TONES {
                p.speaker.sound((13 - i) * 100);
                p.clock.sleep(TONE_MS);
            }
        }
        Ok(MonthEndOutcome::PlayOn)
    }
}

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
        show_box(*presenter, *input, *clock, *speaker, title, text);
        Ok(())
    })
}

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

pub fn new_year_screen(g: &mut GameState, p: &mut Ports) -> Result<(), Real48Error> {
    let year = g.calendar.date.year;
    price_chart(&g.start.history.oil, "str_0ab6_18d3", year, g.sound_on, p)?;
    price_chart(&g.start.history.land, "str_0ab6_18d9", year, g.sound_on, p)?;
    if year == 1999 {
        if g.sound_on {
            play_tune(p, &TUNE_1999);
        }
        message_box(p, Line::msg("str_0ab6_18df"), Line::msg("str_0ab6_18e6"));
        g.calendar.play_time_origin += 2;
    } else {
        let year_text = Param::Text(format!("{:4}", u32::from(year) + 1));
        let text = Line::with("str_0ab6_190b", vec![year_text]).then(Line::msg("str_0ab6_1914"));
        message_box(p, Line::msg("str_0ab6_1902"), text);
    }
    p.presenter.show(View::MainScreenRestore);
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChartScale {
    pub min: Real48,
    pub k: Real48,
    pub step: Real48,
}

impl ChartScale {
    pub fn of(prices: &[Real48; 12]) -> Result<ChartScale, Real48Error> {
        let mut min = Real48::from_regs(0x9F, 0x2800, 0x6E6B);
        let mut max = Real48::ZERO;
        for &x in prices {
            if x.cmp(min) == Ordering::Less {
                min = x;
            }
            if x.cmp(max) == Ordering::Greater {
                max = x;
            }
        }
        if max.cmp(min) == Ordering::Equal {
            return Ok(ChartScale { min, k: Real48::ZERO, step: Real48::ZERO });
        }
        let thirteen = Real48::from_regs(0x84, 0, 0x5000);
        let k = thirteen.div(max.sub(min)?)?;
        let step = max.sub(min)?.div(thirteen)?;
        Ok(ChartScale { min, k, step })
    }

    pub fn scaled(&self, price: Real48) -> Result<Real48, Real48Error> {
        price.sub(self.min)?.mul(self.k)
    }

    pub fn label(&self, row: u8) -> Result<Real48, Real48Error> {
        Real48::from_i32(15 - i32::from(row)).mul(self.step)?.add(self.min)
    }
}

fn price_chart(prices: &[Real48; 12], name: &'static str, year: u16, sound_on: bool, p: &mut Ports) -> Result<(), Real48Error> {
    let scale = ChartScale::of(prices)?;
    p.presenter.show(View::Text(Line::msg("str_0ab6_12e1")));
    let field = Line::msg("str_0ab6_12f4").then(Line::msg(name)).then(Line::msg("str_0ab6_1306"));
    let heading = field.then(Line::param(Param::Int(i64::from(year)))).then(Line::msg("str_0ab6_130a"));
    p.presenter.show(View::Text(heading));
    for row in (3..=15u8).step_by(2) {
        let label = str_real(scale.label(row)?, 3, 0, TEXT_MAX)?;
        p.presenter.show(View::ChartLabel { row, label });
    }
    p.presenter.show(View::ChartMonths);
    for (month, &price) in (1..=12u8).zip(prices) {
        let height = scale.scaled(price)?.round()?.wrapping_add(1);
        if sound_on {
            p.speaker.sound(bar_hz(height)?);
        }
        p.clock.sleep(BAR_TONE_MS);
        p.speaker.no_sound();
        p.clock.sleep(BAR_PAUSE_MS);
        p.presenter.show(View::ChartBar { month, height });
    }
    wait_for_key(p.input);
    Ok(())
}

pub fn bar_hz(height: i32) -> Result<u16, Real48Error> {
    let (ax, bx, dx) = TWELVE;
    let x = Real48::from_i32(height).div(Real48::from_regs(ax, bx, dx))?.mul(Real48::from_bytes(NOTE_FREQ_4))?;
    Ok(x.add(Real48::from_i32(1))?.round()? as u16)
}

fn beep(p: &mut Ports, hz: u16) {
    p.speaker.sound(hz);
    p.clock.sleep(TONE_MS);
    p.speaker.no_sound();
}

fn current(g: &GameState) -> usize {
    usize::from(g.turns.current) - 1
}

fn now(p: &Ports) -> i32 {
    p.clock.now().second_of_day() as i32
}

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
        check(Bill::MafiaShare(Real48::from_i32(7)), Line::msg("str_0000_01cf"), "str_0000_01d5");
    }

    #[test]
    fn house_bill_box() {
        check(Bill::House(Real48::from_i32(7)), Line::msg("str_0000_01dd"), "str_0000_01e9");
    }

    #[test]
    fn land_bill_box() {
        check(Bill::Land(Real48::from_i32(7)), Line::msg("str_0000_01f4"), "str_0000_01e9");
    }

    #[test]
    fn detective_fee_box() {
        check(Bill::DetectiveFee(Real48::from_i32(7)), Line::with("ds_05a9", vec![]), "str_0000_0189");
    }
}
