//! KOM-272: `komersant::play` rewinds the music file at the game's start (`OpenMusicFile` again, 0AB6:0D5B). No golden replay
//! can see it: the replay hands out a key at every read, so the intro's animation ends at its first frame and the music never
//! moves before the rewind. Here the animation runs past frame 500, where it plays the music silently (0AB6:0B6D-0B93).
#[allow(dead_code)]
mod support;

use app::ports::{CrtLine, Key, PlayerInput, View, NO_LIMIT};
use support::play::play;
use support::replay::ReplayInput;
use support::run::Run;

/// Polls the animation lets pass with no key: frame 500 comes after at least 500 of them.
const IDLE_POLLS: usize = 1000;
/// From this frame on the animation plays the music file (0AB6:0B6D-0B93, `MUSIC_FROM_FRAME` of `app::registration`).
const MUSIC_FROM_FRAME: usize = 500;

/// The replay's keys, but the first `IDLE_POLLS` timed waits after the first key end with no key, as a player who waits does.
/// A read with no time limit always gets a key, as from the real terminal.
struct Waiting {
    input: ReplayInput,
    idle: usize,
}
impl PlayerInput for Waiting {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        if wait_ms != NO_LIMIT && self.input.consumed() == 1 && self.idle < IDLE_POLLS {
            self.idle += 1;
            return None;
        }
        self.input.next_key(wait_ms)
    }
    fn read_line(&mut self, max: usize) -> String {
        self.input.read_line(max)
    }
    fn flush(&mut self) {
        self.input.flush()
    }
    fn key_pressed(&mut self) -> bool {
        self.input.key_pressed()
    }
    fn input_line(&mut self) -> &mut CrtLine {
        self.input.input_line()
    }
}

#[test]
fn the_game_starts_with_the_music_file_from_its_first_record() {
    let run = Run::load("bank-seed-78563412-aligned").unwrap();
    // the intro and registration
    let played = play(run.seed, run.keys[..7].to_vec(), |input| Waiting { input, idle: 0 });
    assert!(played.ran_out, "the game asks for key 8 on the main screen");
    assert_eq!(played.input.idle, IDLE_POLLS, "the animation waited");
    // each frame the key does not end puts its letter out (0AB6:0B93-0BB6), after that frame's music step
    let frames = played.views.iter().filter(|(k, v)| *k == 1 && matches!(v, View::IntroLetter { lit: false, .. })).count();
    assert!(frames >= MUSIC_FROM_FRAME, "the animation ended after {frames} frames, before the music");
    let fresh = support::shipped_music().unwrap();
    let mut moved = fresh.clone();
    moved.next_note();
    assert_ne!(moved, fresh, "a note read moves the music");
    assert_eq!(played.state.expect("the game started").music, Some(fresh), "the music read from its first record");
}
