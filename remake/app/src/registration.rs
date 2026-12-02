//! UC1: the intro's key reads and `sound_on`, the frame and key bar, and title and registration
//! (`spec/intro-credits.md` rules 2 to 11, fault 1). Intro/credits has no domain module (`docs/architecture.md` § 2): this
//! is a use case and message ids. Text is `View::Text`, a box `View::MessageBox`. Tones go through `Speaker`
//! (`spec/departures.md`, Sound); delays go through `Clock::sleep` (Delays).
use crate::bankruptcy::{message_box, Ports};
use crate::ports::presenter::INTRO_NO_TITLE;
use crate::ports::{command_key, wait_for_key, Key, Line, MessageId, Param, Presenter, View};
use crate::sound::{note_hz, Music};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use domain::high_scores::NAME_MAX;
use domain::real48::Real48;

/// The transition picture (rule 2).
const PICTURE: MessageId = MessageId("img_0ab6_205b");
/// The words of intro boxes 1 to 3: « Rada », « (c) », « 1991 » (rule 3).
const BOX_WORDS: [MessageId; 3] = [MessageId("ds_0108"), MessageId("ds_010f"), MessageId("ds_0116")];
/// The frame's «Rada Ltd.» and «1991» (rule 7).
const FRAME_CREDITS: [MessageId; 2] = [MessageId("str_0ab6_0c4b"), MessageId("str_0ab6_0c55")];
/// The key bar: key name, `'-'`, title, for F1 to F4, F9 and Esc (rule 7).
const KEY_NAMES: [MessageId; 6] =
    [MessageId("ds_011e"), MessageId("ds_0122"), MessageId("ds_0126"), MessageId("ds_012a"), MessageId("ds_012e"), MessageId("ds_0132")];
const KEY_DASH: MessageId = MessageId("str_0ab6_0c5a");
const KEY_TITLES: [MessageId; 6] =
    [MessageId("ds_0136"), MessageId("ds_0141"), MessageId("ds_014c"), MessageId("ds_0157"), MessageId("ds_0162"), MessageId("ds_016d")];
/// The notice box, verbatim credit and contact lines (rule 8), then the remaster credit (R46).
const NOTICE: [MessageId; 9] = [
    MessageId("str_0ab6_1a6c"),
    MessageId("str_0ab6_1a7a"),
    MessageId("str_0ab6_1aa0"),
    MessageId("str_0ab6_1abd"),
    MessageId("str_0ab6_1af2"),
    MessageId("str_0ab6_1b0c"),
    MessageId("str_0ab6_1b1c"),
    MessageId("rmk_credit_remaster"),
    MessageId("rmk_credit_github"),
];
const RADA: MessageId = MessageId("str_0ab6_1b2e");
const WELCOME_UNHAPPY: MessageId = MessageId("str_0ab6_1b33");
const WELCOME: MessageId = MessageId("str_0ab6_1b59");
const COUNT_TITLE: MessageId = MessageId("str_0ab6_1b7c");
const COUNT_QUESTION: MessageId = MessageId("str_0ab6_1b88");
const BUREAUCRAT: MessageId = MessageId("str_0ab6_1bc2");
const PLAYER: MessageId = MessageId("str_0ab6_1bcb");
const MUST_REGISTER: MessageId = MessageId("str_0ab6_1bd2");
/// «Имя [10 букв] :» with the line typed so far.
const NAME_ENTRY: MessageId = MessageId("str_0ab6_1bf5");
const UNDERLINE: MessageId = MessageId("str_0ab6_1c05");
const GET_TO_WORK: MessageId = MessageId("str_0ab6_1c22");

/// The animation frame's `Delay(80)` (rule 5), used as the wait of each poll for the key.
const FRAME_MS: u32 = 80;
/// The `Delay(40)` after the falling note of letter 13 (0AB6:0B64-0B68).
const FALL_MS: u32 = 40;
/// `intro_tune_notes[1..4]` (DS:00FC), the semitones of letters 4 to 7 in octave 3 (0AB6:0AB9-0B04).
const INTRO_TUNE: [u8; 4] = [1, 3, 5, 3];
/// The animated letters run 4 to 15 (0AB6:0A51-0A63).
const FIRST_LETTER: u8 = 4;
const LAST_LETTER: u8 = 15;
/// From frame 500 on, with the music file open, the intro is silent and paced by the music (0AB6:0B6D-0B93).
const MUSIC_FROM_FRAME: u16 = 500;
/// ScreenTransition's last tone, `Sound(60)`, `Delay(2)`, `NoSound`, whatever `sound_on` is (0AB6:081F-0831).
const TRANSITION_HZ: u16 = 60;
const TRANSITION_MS: u32 = 2;
/// Crt's input line: Input's `BufSize` 80h (1400:033A) less 2 (1400:039C).
const LINE_MAX: usize = 126;

pub struct Registration {
    /// `player_count` DS:4694
    pub player_count: u8,
    /// `player_name[1..player_count]`, index `p - 1`
    pub names: Vec<String>,
    /// `sound_on` DS:469E
    pub sound_on: bool,
}

/// `Intro` (0AB6:084D): reads two keys and returns `sound_on`. Its transition draw is presenter-local (departures, Clock seed).
/// `music` is the music file when it was found (`OpenMusicFile`, 0AB6:08A0). `banner_len` is the banner's length in the
/// catalogue's language: the slide-in and the letter loop run over it (`spec/departures.md`, Translated banner).
pub fn intro(p: &mut Ports, music: Option<&mut Music>, banner_len: usize) -> bool {
    // the original's banner is 15 characters; its loops stop there (0AB6:09E9, 0AB6:0A51)
    let last = banner_len.clamp(usize::from(FIRST_LETTER), usize::from(LAST_LETTER)) as u8;
    p.presenter.show(view(PICTURE)); // orig: 0AB6:088B
    p.speaker.sound(TRANSITION_HZ); // orig: 0AB6:081F-0831
    p.clock.sleep(TRANSITION_MS);
    p.speaker.no_sound();
    wait_for_key(p.input); // orig: 0AB6:0898
    open_boxes(p);
    show_banner(p, last);
    let key = animate(p, music, last); // orig: 0AB6:0A51-0BC4, the key read at 0AB6:0BCC
    p.speaker.no_sound(); // orig: 0AB6:0BC7
    (1..=10).rev().for_each(|i| p.presenter.show(View::IntroBoxClose(i))); // orig: 0AB6:0BE4-0C2A
    command_key(key) != Key::Del // orig: 0AB6:0BD4-0BE1
}

/// `DrawCreditsAndKeyBar` (0AB6:0C5C), rule 7.
pub fn draw_frame(presenter: &mut dyn Presenter) {
    FRAME_CREDITS.into_iter().for_each(|id| presenter.show(view(id))); // orig: 0AB6:0C80-0C9B
    for (name, title) in KEY_NAMES.into_iter().zip(KEY_TITLES) {
        [name, KEY_DASH, title].into_iter().for_each(|id| presenter.show(view(id))); // orig: 0AB6:0CB0-0D47
    }
}

/// `TitleAndRegistration` (0AB6:1C3A), rules 8 to 11, with the intro's `sound_on`.
pub fn title_and_registration(sound_on: bool, p: &mut Ports) -> Registration {
    show_notice(sound_on, p);
    let sound_on = welcome(p);
    let player_count = ask_player_count(p);
    let names = (1..=player_count).map(|n| register_player(n, sound_on, p)).collect();
    Registration { player_count, names, sound_on }
}

fn view(id: MessageId) -> View {
    View::Text(Line::of(id, vec![]))
}

fn boxed(p: &mut Ports, title: MessageId, text: MessageId) -> Key {
    message_box(p, Line::of(title, vec![]), Line::of(text, vec![]))
}

/// Rule 3: twelve steps; steps 1 to 7 draw a box, and boxes 1 to 3 carry the words. Its notes are silent (`sound_on` is 0 here).
fn open_boxes(p: &mut Ports) {
    for i in 1..=12u32 {
        if i < 8 {
            let title = BOX_WORDS.get(i as usize - 1).copied().unwrap_or(INTRO_NO_TITLE); // orig: 0AB6:08C2-08EB
            p.presenter.show(View::IntroBox { i: i as u8, title: Line::of(title, vec![]) }); // orig: 0AB6:08F7-092F
        }
        p.clock.sleep(if i < 8 { 10 * i } else { 160 }); // orig: 0AB6:0934-0951
        p.clock.sleep(10);
    }
    p.clock.sleep(160);
}

/// Rule 4: the banner, one letter more each `Delay(100)`; with a banner of `last` characters, only the steps that write one.
fn show_banner(p: &mut Ports, last: u8) {
    for i in LAST_LETTER + 1 - last..=LAST_LETTER {
        p.presenter.show(View::IntroBanner(i)); // orig: 0AB6:09FD-0A24
        p.clock.sleep(100); // orig: 0AB6:0A29-0A2E
    }
}

/// Rule 5: the animation frames run until a key is pressed; that key is the one rule 6 reads. Every `Delay` of a frame is a
/// wait for the key, so a key ends the frame at once (the original tests `KeyPressed` at the frame's end, 0AB6:0BBB).
fn animate(p: &mut Ports, mut music: Option<&mut Music>, last: u8) -> Key {
    let mut sound_on = true; // orig: 0AB6:0A4C
    let (mut letter, mut fall_octave, mut frame) = (LAST_LETTER, 5u8, 0u16); // orig: 0AB6:0A3E, 0AB6:0A49
    loop {
        letter = if letter >= last { FIRST_LETTER } else { letter + 1 }; // orig: 0AB6:0A51-0A63, to the banner's end
        p.presenter.show(View::IntroLetter { letter, lit: true }); // orig: 0AB6:0A63-0A9C
        if sound_on {
            if let Some(k) = p.input.next_key(FRAME_MS) {
                return k; // orig: 0AB6:0AA9-0AB4
            }
        }
        match INTRO_TUNE.get(usize::from(letter - FIRST_LETTER)) {
            Some(&semitone) if sound_on => p.speaker.sound(note_hz(3, semitone)), // orig: 0AB6:0AB9-0B09
            _ => p.speaker.no_sound(),                                          // orig: 0AB6:0B0B
        }
        if letter == 13 && sound_on {
            p.speaker.sound(note_hz(fall_octave, 3)); // orig: 0AB6:0B10-0B50
            fall_octave = if fall_octave > 2 { fall_octave - 1 } else { 5 }; // orig: 0AB6:0B55-0B60
            if let Some(k) = p.input.next_key(FALL_MS) {
                return k;
            }
        }
        frame = frame.wrapping_add(1); // orig: 0AB6:0B6D, the Word DS:4874
        if let Some(m) = music.as_deref_mut().filter(|_| frame >= MUSIC_FROM_FRAME) {
            sound_on = false; // orig: 0AB6:0B83
            if let Some(k) = silent_music_step(p, m) {
                return k; // orig: 0AB6:0B88
            }
            frame = MUSIC_FROM_FRAME; // orig: 0AB6:0B8D
        }
        p.presenter.show(View::IntroLetter { letter, lit: false }); // orig: 0AB6:0B93-0BB6
    }
}

/// `PlayMusicStep` with `sound_on` 0 (`spec/comcase-cmr.md` § Callers, Intro): no tone, only its delays, each a wait for the key.
fn silent_music_step(p: &mut Ports, music: &mut Music) -> Option<Key> {
    let note = music.next_note();
    if let Some(k) = p.input.next_key(note.tone_ms) {
        return Some(k);
    }
    p.speaker.no_sound();
    p.input.next_key(note.rest_ms).or_else(|| p.input.next_key(note.tail_ms))
}

/// Rule 8: the notice box, the siren if `sound_on`, `Delay(300)`.
fn show_notice(sound_on: bool, p: &mut Ports) {
    NOTICE.into_iter().for_each(|id| p.presenter.show(view(id))); // orig: 0AB6:1CDB-1D86
    if sound_on {
        for i in 1..=250u16 {
            p.speaker.sound(5020 - 20 * i); // orig: 0AB6:1D8B-1DC2
            p.clock.sleep(8);
        }
    }
    p.clock.sleep(300); // orig: 0AB6:1DC4
    p.speaker.no_sound(); // orig: 0AB6:1DCD
}

/// Rule 9 and fault 1: the extra box has no else, and only the second box's key sets `sound_on`.
fn welcome(p: &mut Ports) -> bool {
    let threshold = Real48::from_regs(0xCD7C, 0xCCCC, 0x4CCC); // 0.05000000000001137
    if p.random.random_real().cmp(threshold) == Ordering::Less {
        boxed(p, RADA, WELCOME_UNHAPPY); // orig: 0AB6:1DD2-1DF6
    }
    command_key(boxed(p, RADA, WELCOME)) != Key::Del // orig: 0AB6:1DF9-1E18
}

/// Rule 10: the box repeats until the key is `1` to `5`; no draw.
fn ask_player_count(p: &mut Ports) -> u8 {
    loop {
        if let Key::Char(c @ '1'..='5') = boxed(p, COUNT_TITLE, COUNT_QUESTION) {
            return c as u8 - b'0'; // orig: 0AB6:1E1B-1E45
        }
    }
}

/// Rule 11 for player `n`: the window, the entry until the name is not empty, the greeting.
fn register_player(n: u8, sound_on: bool, p: &mut Ports) -> String {
    p.presenter.show(view(BUREAUCRAT)); // orig: 0AB6:1E61-1E72
    if sound_on {
        p.speaker.sound(30); // orig: 0AB6:1E77-1E82
    }
    p.presenter.show(View::Text(Line::of(PLAYER, vec![Param::Int(i64::from(n))])));
    p.presenter.show(view(MUST_REGISTER)); // orig: 0AB6:1E87-1EC5
    if sound_on {
        p.clock.sleep(700); // orig: 0AB6:1ECA-1EE2
    }
    p.speaker.no_sound(); // orig: 0AB6:1EE2
    let mut tries = 1u8; // orig: 0AB6:1F0B, the byte DS:468C
    let name = loop {
        if sound_on {
            p.speaker.sound(u16::from(tries) * 10); // orig: 0AB6:1F10-1F22, held until the first key (0AB6:1F27-1F2E)
        }
        let name: String = read_line(p).chars().take(NAME_MAX).collect(); // orig: 0AB6:1F40-1F65, 1462:182A
        if !name.is_empty() {
            break name; // orig: 0AB6:1F6A-1F7F
        }
        tries = tries.wrapping_add(1); // orig: 0AB6:1F6A
    };
    p.presenter.show(view(UNDERLINE)); // orig: 0AB6:1F81-1FA0
    if sound_on {
        for i in 1..=200u16 {
            p.speaker.sound(20040 - 100 * i); // orig: 0AB6:1FAC-1FF5
            p.clock.sleep(5);
            p.speaker.sound(100 * i);
            p.clock.sleep(5);
        }
    }
    p.clock.sleep(200); // orig: 0AB6:1FF7
    p.speaker.no_sound(); // orig: 0AB6:2000
    p.presenter.show(View::Text(Line::name(&name).then(Line::of(GET_TO_WORK, vec![])))); // orig: 0AB6:2005-203E
    p.clock.sleep(1500); // orig: 0AB6:2043
    name
}

/// Crt's input line (1400:0391) on `Input`'s buffer (`PlayerInput::input_line`), one key at a time; the window shows the line
/// before each read. The first key also ends the name tone: `NoSound` follows the `KeyPressed` loop, whatever `sound_on` is
/// (0AB6:1F3B).
fn read_line(p: &mut Ports) -> String {
    p.input.input_line().start();
    let mut first = true;
    loop {
        p.presenter.show(View::Text(Line::of(NAME_ENTRY, vec![Param::Text(p.input.input_line().line())])));
        let key = wait_for_key(p.input);
        if core::mem::take(&mut first) {
            p.speaker.no_sound();
        }
        if p.input.input_line().key(key, LINE_MAX) {
            return p.input.input_line().line();
        }
    }
}
