//! KOM-248 (AD1): `komersant::play`, the game loop the binary runs, ends a quit with the toolkit advert
//! (`spec/intro-credits.md` rules 17 and 18, 0000:5CC7-5CED), and a `Halt(1)` end of the main loop does not show it.
#[allow(dead_code)]
mod support;

use adapter_random::OriginalRandom;
use app::bankruptcy::Ports;
use app::main_screen::{GameError, GameState, MonthEndOutcome};
use app::month_end::MonthEnd;
use app::ports::{Key, RandomSource, View};
use komersant::{MonthEndProbe, NoScreen};
use support::play::{play, play_on, Ports as PlayPorts};
use support::replay::replay;
use support::run::Run;

fn is_advert(v: &View) -> bool {
    matches!(v, View::ToolkitAdvert | View::ToolkitAdvertMore)
}

/// The bank-seed run's first 10 keys reach the main screen; Esc and `1` quit the one player (keys 11, 12), Esc leaves the year
/// results (key 13), key 14 ends screen 1 and key 15 screen 2, and the game ends without asking for another key.
#[test]
fn the_last_quit_ends_with_both_advert_screens() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let mut keys = run.keys[..10].to_vec();
    keys.extend([Key::Esc, Key::Char('1'), Key::Esc, Key::Enter, Key::Char('x')]);
    let played = play(run.seed, keys, |input| input);
    assert!(!played.ran_out, "the game ends after key 15");
    let adverts: Vec<(usize, &View)> = played.views.iter().filter(|(_, v)| is_advert(v)).map(|(k, v)| (*k, v)).collect();
    assert_eq!(adverts, [(13, &View::ToolkitAdvert), (14, &View::ToolkitAdvertMore)]);
    assert!(matches!(played.views.last(), Some((14, View::ToolkitAdvertMore))), "nothing is drawn after screen 2");
    let tables = played.views.iter().position(|(_, v)| matches!(v, View::HighScores { .. })).unwrap();
    let first = played.views.iter().position(|(_, v)| is_advert(v)).unwrap();
    assert!(tables < first, "the year results come first");
}

/// The month end as `NextPlayer` leaves it when every player is out (turn-calendar rule 18.1, 0DB6:1500): `GameOver`, which the
/// real `MonthEnd` returns too (`app/tests/main_screen.rs`, a halt at the year end); the tick then ends the game, `Halt(1)`.
struct AllOut;
impl MonthEndProbe for AllOut {
    fn run(&mut self, _: &mut MonthEnd, _: &mut GameState, _: &mut Ports) -> Result<MonthEndOutcome, GameError> {
        Ok(MonthEndOutcome::GameOver)
    }
}

/// Intro rule 17: the main loop's `TickEnd::GameOver` (the tick's `Halt(1)`, `komersant/src/lib.rs`) returns with no year results,
/// no wipe of the normal end and no advert. The first month end, at the game's start, halts; the game ends with keys left.
#[test]
fn a_halt_in_the_main_loop_shows_no_advert() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let mut keys = run.keys[..10].to_vec();
    keys.extend([Key::Enter, Key::Enter, Key::Enter]);
    let (mut input, mut clock, mut presenter) = replay(keys);
    let mut random = |_| Box::new(OriginalRandom::new(run.seed)) as Box<dyn RandomSource>;
    let mut probe = AllOut;
    let ports = PlayPorts { presenter: &mut presenter, input: &mut input, clock: &mut clock, screen: &NoScreen, month_end_probe: Some(&mut probe), random: &mut random };
    play_on(ports, &mut None).expect("the game ends with no panic, keys left");
    assert!(input.consumed() < 13, "the halt ended the game before the keys ran out");
    assert!(!presenter.views.iter().any(|(_, v)| is_advert(v)), "Halt(1): no advert");
}
