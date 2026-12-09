use crate::bankruptcy::{message_box, Ports};
use crate::ports::presenter::INTRO_NO_TITLE;
use crate::ports::{command_key, wait_for_key, Key, Line, MessageId, Param, Presenter, View};
use crate::quit::{CONFIRM, QUIT_TITLE};
use crate::sound::{note_hz, Music};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use domain::high_scores::NAME_MAX;
use domain::real48::Real48;

const PICTURE: MessageId = MessageId("img_0ab6_205b");
const BOX_WORDS: [MessageId; 3] = [MessageId("ds_0108"), MessageId("ds_010f"), MessageId("ds_0116")];
const FRAME_CREDITS: [MessageId; 2] = [MessageId("str_0ab6_0c4b"), MessageId("str_0ab6_0c55")];
const KEY_NAMES: [MessageId; 6] =
    [MessageId("ds_011e"), MessageId("ds_0122"), MessageId("ds_0126"), MessageId("ds_012a"), MessageId("ds_012e"), MessageId("ds_0132")];
const KEY_DASH: MessageId = MessageId("str_0ab6_0c5a");
const KEY_TITLES: [MessageId; 6] =
    [MessageId("ds_0136"), MessageId("ds_0141"), MessageId("ds_014c"), MessageId("ds_0157"), MessageId("ds_0162"), MessageId("ds_016d")];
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
const NAME_ENTRY: MessageId = MessageId("str_0ab6_1bf5");
const QUIT_QUESTION: MessageId = MessageId("rmk_quit_start");
const UNDERLINE: MessageId = MessageId("str_0ab6_1c05");
const GET_TO_WORK: MessageId = MessageId("str_0ab6_1c22");

const FRAME_MS: u32 = 80;
const FALL_MS: u32 = 40;
const INTRO_TUNE: [u8; 4] = [1, 3, 5, 3];
const FIRST_LETTER: u8 = 4;
const LAST_LETTER: u8 = 15;
const MUSIC_FROM_FRAME: u16 = 500;
const TRANSITION_HZ: u16 = 60;
const TRANSITION_MS: u32 = 2;
const LINE_MAX: usize = 126;

pub struct Registration {
    pub player_count: u8,
    pub names: Vec<String>,
    pub sound_on: bool,
}

pub fn intro(p: &mut Ports, music: Option<&mut Music>, banner_len: usize) -> bool {
    let last = banner_len.clamp(usize::from(FIRST_LETTER), usize::from(LAST_LETTER)) as u8;
    p.presenter.show(view(PICTURE));
    p.speaker.sound(TRANSITION_HZ);
    p.clock.sleep(TRANSITION_MS);
    p.speaker.no_sound();
    wait_for_key(p.input);
    open_boxes(p);
    show_banner(p, last);
    let key = animate(p, music, last);
    p.speaker.no_sound();
    (1..=10).rev().for_each(|i| p.presenter.show(View::IntroBoxClose(i)));
    let sound_on = command_key(key) != Key::Del;
    p.speaker.set_on(sound_on);
    sound_on
}

pub fn draw_frame(presenter: &mut dyn Presenter) {
    FRAME_CREDITS.into_iter().for_each(|id| presenter.show(view(id)));
    for (name, title) in KEY_NAMES.into_iter().zip(KEY_TITLES) {
        [name, KEY_DASH, title].into_iter().for_each(|id| presenter.show(view(id)));
    }
}

pub fn title_and_registration(sound_on: bool, p: &mut Ports) -> Option<Registration> {
    show_notice(sound_on, p);
    let sound_on = welcome(p);
    loop {
        let player_count = ask_player_count(p)?;
        let names: Option<Vec<String>> = (1..=player_count).map(|n| register_player(n, sound_on, p)).collect();
        if let Some(names) = names {
            return Some(Registration { player_count, names, sound_on });
        }
        draw_notice(p);
    }
}

fn view(id: MessageId) -> View {
    View::Text(Line::of(id, vec![]))
}

fn boxed(p: &mut Ports, title: MessageId, text: MessageId) -> Key {
    message_box(p, Line::of(title, vec![]), Line::of(text, vec![]))
}

fn open_boxes(p: &mut Ports) {
    for i in 1..=12u32 {
        if i < 8 {
            let title = BOX_WORDS.get(i as usize - 1).copied().unwrap_or(INTRO_NO_TITLE);
            p.presenter.show(View::IntroBox { i: i as u8, title: Line::of(title, vec![]) });
        }
        p.clock.sleep(if i < 8 { 10 * i } else { 160 });
        p.clock.sleep(10);
    }
    p.clock.sleep(160);
}

fn show_banner(p: &mut Ports, last: u8) {
    for i in LAST_LETTER + 1 - last..=LAST_LETTER {
        p.presenter.show(View::IntroBanner(i));
        p.clock.sleep(100);
    }
}

fn animate(p: &mut Ports, mut music: Option<&mut Music>, last: u8) -> Key {
    let mut sound_on = true;
    let (mut letter, mut fall_octave, mut frame) = (LAST_LETTER, 5u8, 0u16);
    loop {
        letter = if letter >= last { FIRST_LETTER } else { letter + 1 };
        p.presenter.show(View::IntroLetter { letter, lit: true });
        if sound_on {
            p.clock.sleep(FRAME_MS);
        }
        match INTRO_TUNE.get(usize::from(letter - FIRST_LETTER)) {
            Some(&semitone) if sound_on => p.speaker.sound(note_hz(3, semitone)),
            _ => p.speaker.no_sound(),
        }
        if letter == 13 && sound_on {
            p.speaker.sound(note_hz(fall_octave, 3));
            fall_octave = if fall_octave > 2 { fall_octave - 1 } else { 5 };
            p.clock.sleep(FALL_MS);
        }
        frame = frame.wrapping_add(1);
        if let Some(m) = music.as_deref_mut().filter(|_| frame >= MUSIC_FROM_FRAME) {
            sound_on = false;
            silent_music_step(p, m);
            frame = MUSIC_FROM_FRAME;
        }
        p.presenter.show(View::IntroLetter { letter, lit: false });
        if p.input.key_pressed() {
            return wait_for_key(p.input);
        }
    }
}

fn silent_music_step(p: &mut Ports, music: &mut Music) {
    let note = music.next_note();
    p.clock.sleep(note.tone_ms);
    p.speaker.no_sound();
    p.clock.sleep(note.rest_ms);
    p.clock.sleep(note.tail_ms);
}

fn show_notice(sound_on: bool, p: &mut Ports) {
    draw_notice(p);
    if sound_on {
        for i in 1..=250u16 {
            p.speaker.sound(5020 - 20 * i);
            p.clock.sleep(8);
        }
    }
    p.clock.sleep(300);
    p.speaker.no_sound();
}

fn draw_notice(p: &mut Ports) {
    NOTICE.into_iter().for_each(|id| p.presenter.show(view(id)));
}

fn welcome(p: &mut Ports) -> bool {
    let threshold = Real48::from_regs(0xCD7C, 0xCCCC, 0x4CCC);
    if p.random.random_real().cmp(threshold) == Ordering::Less {
        boxed(p, RADA, WELCOME_UNHAPPY);
    }
    let sound_on = command_key(boxed(p, RADA, WELCOME)) != Key::Del;
    p.speaker.set_on(sound_on);
    sound_on
}

fn ask_player_count(p: &mut Ports) -> Option<u8> {
    loop {
        match boxed(p, COUNT_TITLE, COUNT_QUESTION) {
            Key::Char(c @ '1'..='5') => return Some(c as u8 - b'0'),
            Key::Esc if confirms_quit(p) => return None,
            _ => {}
        }
    }
}

fn confirms_quit(p: &mut Ports) -> bool {
    CONFIRM.contains(&boxed(p, MessageId(QUIT_TITLE), QUIT_QUESTION))
}

fn register_player(n: u8, sound_on: bool, p: &mut Ports) -> Option<String> {
    p.presenter.show(view(BUREAUCRAT));
    if sound_on {
        p.speaker.sound(30);
    }
    p.presenter.show(View::Text(Line::of(PLAYER, vec![Param::Int(i64::from(n))])));
    p.presenter.show(view(MUST_REGISTER));
    if sound_on {
        p.clock.sleep(700);
    }
    p.speaker.no_sound();
    let mut tries = 1u8;
    let name = loop {
        if sound_on {
            p.speaker.sound(u16::from(tries) * 10);
        }
        let name: String = read_line(p)?.chars().take(NAME_MAX).collect();
        if !name.is_empty() {
            break name;
        }
        tries = tries.wrapping_add(1);
    };
    p.presenter.show(view(UNDERLINE));
    if sound_on {
        for i in 1..=200u16 {
            p.speaker.sound(20040 - 100 * i);
            p.clock.sleep(5);
            p.speaker.sound(100 * i);
            p.clock.sleep(5);
        }
    }
    p.clock.sleep(200);
    p.speaker.no_sound();
    p.presenter.show(View::Text(Line::name(&name).then(Line::of(GET_TO_WORK, vec![]))));
    p.clock.sleep(1500);
    Some(name)
}

fn read_line(p: &mut Ports) -> Option<String> {
    p.input.input_line().start();
    p.input.input_line().esc_cancels = true;
    let mut first = true;
    let line = loop {
        p.presenter.show(View::Text(Line::of(NAME_ENTRY, vec![Param::Text(p.input.input_line().line())])));
        let key = wait_for_key(p.input);
        if core::mem::take(&mut first) {
            p.speaker.no_sound();
        }
        if p.input.input_line().key(key, LINE_MAX) {
            break p.input.input_line().line();
        }
    };
    p.input.input_line().esc_cancels = false;
    (!p.input.input_line().cancelled()).then_some(line)
}
