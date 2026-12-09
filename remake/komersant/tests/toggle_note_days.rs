#[allow(dead_code)]
mod support;

use adapter_terminal::draw::Canvas;
use app::bankruptcy::Ports;
use app::main_screen::{show_note, tick_with_note, GameState};
use app::month_end::MonthEnd;
use app::ports::*;
use std::cell::Cell;
use std::rc::Rc;
use support::play::play;
use support::run::Run;

#[derive(Clone)]
struct Clockwork(Rc<Cell<u32>>);
impl Clock for Clockwork {
    fn now(&self) -> Timestamp {
        let ms = self.0.get();
        Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: (ms / 1000) as u8, hundredths: (ms % 1000 / 10) as u8 }
    }
    fn sleep(&mut self, ms: u32) {
        self.0.set(self.0.get() + ms);
    }
}

struct Idle {
    clock: Clockwork,
    stop: u32,
    line: CrtLine,
}
impl PlayerInput for Idle {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        if wait_ms == NO_LIMIT {
            return Some(Key::Esc);
        }
        if self.clock.0.get() >= self.stop {
            return Some(Key::F(2));
        }
        self.clock.sleep(wait_ms);
        None
    }
    fn read_line(&mut self, _: usize) -> String {
        String::new()
    }
    fn flush(&mut self) {}
    fn key_pressed(&mut self) -> bool {
        false
    }
    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.line
    }
}

struct Drawn {
    canvas: Canvas,
    m: adapter_messages::MessagesUk,
    clock: Clockwork,
    row_22: Vec<(u32, View, String)>,
}
impl Presenter for Drawn {
    fn show(&mut self, view: View) {
        self.canvas.show(&view, &self.m).unwrap();
        self.row_22.push((self.clock.0.get(), view, self.canvas.screen.row_text(22)));
    }
}

struct Silent;
impl Speaker for Silent {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
    fn beep(&mut self) {}
    fn set_on(&mut self, _: bool) {}
}

fn game() -> (GameState, u32) {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let played = play(run.seed, run.keys[..10].to_vec(), |input| input);
    (played.state.unwrap(), run.seed)
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_note_lasts_2_s_through_the_days_at_both_speeds() {
    for divisor in [1, 2] {
        let (mut g, seed) = game();
        g.start.game_speed_divisor = divisor;
        g.calendar.last_tick_second = 0;
        let clock = Clockwork(Rc::new(Cell::new(100)));
        let mut canvas = Canvas::default();
        let m = adapter_messages::MessagesUk::new().unwrap();
        canvas.show(&View::MainScreen, &m).unwrap();
        let before = canvas.screen.row_text(22);
        let mut drawn = Drawn { canvas, m, clock: clock.clone(), row_22: vec![] };
        let mut input = Idle { clock: clock.clone(), stop: 2_300, line: CrtLine::default() };
        let (mut clk, mut random, mut speaker, mut log) = (clock.clone(), adapter_random::OriginalRandom::new(seed), Silent, NoLog);
        let scores = support::play::original_scores();
        let mut month_end = MonthEnd::new(&scores);
        let mut p = Ports { presenter: &mut drawn, input: &mut input, clock: &mut clk, random: &mut random, speaker: &mut speaker, log: &mut log };
        let mut note = None;
        show_note(SPEED_HIGH_NOTE, &mut p, &mut note);
        tick_with_note(&mut g, &mut p, &mut month_end, &mut note).unwrap();
        let rows = &drawn.row_22;
        let restores = rows.iter().filter(|(t, v, _)| *t < 2_100 && matches!(v, View::RestoreScreen)).count();
        assert_eq!(restores, 3 - divisor as usize, "divisor {divisor}: the days before 2 s");
        let last = rows.iter().rfind(|(t, _, _)| *t < 2_100).unwrap();
        assert!(last.2.contains("Швидкість: висока"), "divisor {divisor}: just before 2 s, after {:?}: {}", last.1, last.2);
        for (t, v, row) in rows.iter().filter(|(_, v, _)| matches!(v, View::RestoreScreen)) {
            assert!(row.contains("Швидкість: висока"), "divisor {divisor}: after the restore at {t} ms ({v:?})");
        }
        let end = rows.iter().find(|(_, v, _)| matches!(v, View::ToggleNoteEnd)).unwrap();
        assert_eq!((end.0, &end.2), (2_100, &before), "divisor {divisor}: gone at 2 s");
    }
}
