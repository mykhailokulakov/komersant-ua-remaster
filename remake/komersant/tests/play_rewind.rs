#[allow(dead_code)]
mod support;

use app::ports::{CrtLine, Key, PlayerInput, View};
use support::play::play;
use support::replay::ReplayInput;
use support::run::Run;

const IDLE_POLLS: usize = 1000;
const MUSIC_FROM_FRAME: usize = 500;

struct Waiting {
    input: ReplayInput,
    idle: usize,
}
impl PlayerInput for Waiting {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        self.input.next_key(wait_ms)
    }
    fn read_line(&mut self, max: usize) -> String {
        self.input.read_line(max)
    }
    fn flush(&mut self) {
        self.input.flush()
    }
    fn key_pressed(&mut self) -> bool {
        if self.input.consumed() == 1 && self.idle < IDLE_POLLS {
            self.idle += 1;
            return false;
        }
        self.input.key_pressed()
    }
    fn input_line(&mut self) -> &mut CrtLine {
        self.input.input_line()
    }
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_game_starts_with_the_music_file_from_its_first_record() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    let played = play(run.seed, run.keys[..7].to_vec(), |input| Waiting { input, idle: 0 });
    assert!(played.ran_out, "the game asks for key 8 on the main screen");
    assert_eq!(played.input.idle, IDLE_POLLS, "the animation waited");
    let frames = played.views.iter().filter(|(k, v)| *k == 1 && matches!(v, View::IntroLetter { lit: false, .. })).count();
    assert!(frames >= MUSIC_FROM_FRAME, "the animation ended after {frames} frames, before the music");
    let fresh = support::shipped_music().unwrap();
    let mut moved = fresh.clone();
    moved.next_note();
    assert_ne!(moved, fresh, "a note read moves the music");
    assert_eq!(played.state.expect("the game started").music, Some(fresh), "the music read from its first record");
}
