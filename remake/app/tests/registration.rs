//! UC1 use case (`spec/intro-credits.md` rules 2, 6 to 11, fault 1) with the port fakes (KOM-101 test cases 1 to 5).
//! The name editor's tests cite Crt's input routine 1400:0391 (rule 11).
mod support;
use app::bankruptcy::Ports;
use app::ports::*;
use app::registration::{draw_frame, intro, title_and_registration, Registration};
use support::*;

/// Seeds just under and at 0.05 × 2^32 = 214748364.8; the threshold is Real48 CD7C CCCC 4CCC = 0.05000000000001137
/// (`tools/real48.py CD7C CCCC 4CCC`, 0AB6:1DD2).
const BELOW: u32 = 214_748_364;
const AT_OR_ABOVE: u32 = 214_748_365;

fn t0() -> Timestamp {
    Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 }
}

fn keys(s: &[Key]) -> Vec<Entry> {
    s.iter().map(|k| Entry::Key(*k)).collect()
}

fn chars(s: &str) -> Vec<Key> {
    s.chars().map(Key::Char).collect()
}

struct Run {
    presenter: FakePresenter,
    result: Registration,
}

/// Title and registration with `sound_on`, one welcome draw from `seed`, and the keys.
fn register(sound_on: bool, seed: u32, k: Vec<Key>) -> Run {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys(&k));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[Draw::Real(random_real_of(seed))]);
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    let result = title_and_registration(sound_on, &mut p);
    input.assert_done();
    Run { presenter, result }
}

fn ids(views: &[View]) -> Vec<&'static str> {
    flat_ids(views)
}

fn count(views: &[View], id: &str) -> usize {
    flat_ids(views).iter().filter(|i| **i == id).count()
}

/// The name of player 1 typed as `typed`, after a one-box welcome and the count `1`.
fn name_of(typed: Vec<Key>) -> (String, Vec<View>) {
    let k = [vec![Key::Enter, Key::Char('1')], typed].concat();
    let run = register(true, AT_OR_ABOVE, k);
    (run.result.names[0].clone(), run.presenter.views)
}

/// The text of each name-entry view, in order.
fn entry_lines(views: &[View]) -> Vec<String> {
    params_of(views, "str_0ab6_1bf5")
        .into_iter()
        .map(|p| match p.as_slice() {
            [Param::Text(t)] => t.clone(),
            p => panic!("name entry view with params {p:?}"),
        })
        .collect()
}

fn run_intro(k: &[Key]) -> (bool, FakePresenter) {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys(k));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[]);
    let sound_on = intro(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog }, None, 15);
    input.assert_done();
    (sound_on, presenter)
}

// ---- Test case 1: intro rule 6, sound_on from the second key ----

#[test]
fn del_as_the_second_key_gives_sound_on_0() {
    assert!(!run_intro(&[Key::Enter, Key::Del]).0);
    assert!(run_intro(&[Key::Enter, Key::Char('2')]).0);
    // KOM-237: an arrow ends the intro and a Ctrl chord ends it with the sound on, as any key but Del (D3h) does
    assert!(run_intro(&[Key::Other(0xC8), Key::Other(0x01)]).0);
}

#[test]
fn del_on_the_welcome_box_gives_sound_on_0() {
    // rule 9 replaces the intro's setting with the second box's key
    let k = [vec![Key::Del, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    assert!(!register(true, AT_OR_ABOVE, k).result.sound_on);
    let k = [vec![Key::Enter, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    assert!(register(false, AT_OR_ABOVE, k).result.sound_on);
}

// ---- Test case 2: rule 9 and fault 1, both welcome boxes ----

#[test]
fn random_real_below_0_05_shows_both_welcome_boxes() {
    let k = [vec![Key::Del, Key::Enter, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    let run = register(true, BELOW, k);
    let welcome: Vec<_> = ids(&run.presenter.views).into_iter().filter(|i| ["str_0ab6_1b33", "str_0ab6_1b59"].contains(i)).collect();
    assert_eq!(welcome, ["str_0ab6_1b33", "str_0ab6_1b59"]);
    assert!(run.result.sound_on, "only the second box's key sets sound_on (fault 1)");
}

#[test]
fn random_real_at_0_05_shows_one_welcome_box() {
    let k = [vec![Key::Enter, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!((count(&run.presenter.views, "str_0ab6_1b33"), count(&run.presenter.views, "str_0ab6_1b59")), (0, 1));
}

// ---- Test case 3: rule 10, the count box ----

#[test]
fn keys_6_0_7_8_repeat_the_count_box_and_consume_no_draw() {
    // ScriptedRandom holds only the welcome draw; an extra draw fails it, and so does an unused one
    let k = [vec![Key::Enter], chars("60781"), chars("a"), vec![Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!(count(&run.presenter.views, "str_0ab6_1b88"), 5);
    assert_eq!(run.result.player_count, 1);
}

#[test]
fn each_player_registers_in_turn() {
    let k = [vec![Key::Enter, Key::Char('2')], chars("ab"), vec![Key::Enter], chars("cd"), vec![Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!((run.result.player_count, run.result.names.clone()), (2, vec!["ab".to_string(), "cd".to_string()]));
    let players = params_of(&run.presenter.views, "str_0ab6_1bcb");
    assert_eq!(players, [vec![Param::Int(1)], vec![Param::Int(2)]]);
}

// ---- Test case 4: rule 11, the name window (1400:0391) ----

#[test]
fn the_name_window_takes_10_letters() {
    // ReadString keeps 10 (1462:182A), ReadLn drops the rest (1462:1771)
    let (name, _) = name_of([chars("abcdefghijkl"), vec![Key::Enter]].concat());
    assert_eq!(name, "abcdefghij");
}

#[test]
fn the_line_holds_126_characters() {
    // BufSize 80h (1400:033A) less 2 (1400:039C); further characters are dropped (1400:03D8)
    let (name, views) = name_of([vec![Key::Char('x'); 130], vec![Key::Enter]].concat());
    assert_eq!(name, "xxxxxxxxxx");
    assert_eq!(entry_lines(&views).last().unwrap().len(), 126);
}

#[test]
fn backspace_erases_one_and_esc_erases_the_line() {
    // 1400:03B3 and 1400:03C0
    let (name, _) = name_of([chars("abx"), vec![Key::Backspace], chars("c"), vec![Key::Enter]].concat());
    assert_eq!(name, "abc");
    let (name, _) = name_of([chars("ab"), vec![Key::Esc], chars("c"), vec![Key::Enter]].concat());
    assert_eq!(name, "c");
}

/// KOM-237 B1: Crt's Ctrl arms (1400:03B7-03CE). Ctrl-S erases one character as Backspace does, Ctrl-A the line as Esc does,
/// and Ctrl-Z is dropped, because Crt's `CheckEOF` (`DS:48EB`) is set to 0 at 1400:0059 and never written again.
#[test]
fn ctrl_s_erases_one_ctrl_a_the_line_and_ctrl_z_nothing() {
    let (name, _) = name_of([chars("a"), vec![Key::Other(0x01)], chars("b"), vec![Key::Enter]].concat());
    assert_eq!(name, "b");
    let (name, _) = name_of([chars("abx"), vec![Key::Other(0x13)], chars("c"), vec![Key::Other(0x1A), Key::Enter]].concat());
    assert_eq!(name, "abc");
}

/// KOM-237: Ctrl+Backspace (7Fh) is not Backspace in Crt's editor: only 08h and 13h erase (1400:03B3, 1400:03B7). It is
/// stored as a character (1400:03D4-03DC), CP866's «⌂», which the name rule drops (R29), so it changes nothing.
#[test]
fn ctrl_backspace_erases_nothing() {
    let (name, _) = name_of([chars("ab"), vec![Key::Other(0x7F)], chars("c"), vec![Key::Enter]].concat());
    assert_eq!(name, "abc");
}

/// KOM-237 B1: Ctrl-D re-types one character and Ctrl-F the rest of the buffer, from the cursor up to the first code below
/// 20h or the end of what the buffer holds (1400:0403-0414). An erased character is still in the buffer, so it comes back.
/// Across players the buffer holds the previous player's line, ended by its CR LF (1400:0426).
#[test]
fn ctrl_d_and_ctrl_f_re_type_from_the_buffer() {
    let (name, _) = name_of([chars("abc"), vec![Key::Backspace, Key::Backspace, Key::Other(0x04), Key::Enter]].concat());
    assert_eq!(name, "ab");
    let (name, _) = name_of([chars("abc"), vec![Key::Esc, Key::Other(0x06), Key::Enter]].concat());
    assert_eq!(name, "abc");
    let k = [vec![Key::Enter, Key::Char('2')], chars("hello"), vec![Key::Enter], chars("j"), vec![Key::Other(0x06), Key::Other(0x06), Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!(run.result.names, ["hello", "jello"]);
    // SI stops it: after "hello" and "ab" the buffer reads "abCRLFoCRLF" with SI 4; "abcd" types over the CR LF up to SI 4,
    // so the 'o' past it is not re-typed
    let lines = [chars("hello"), vec![Key::Enter], chars("ab"), vec![Key::Enter], chars("abcd"), vec![Key::Other(0x06), Key::Enter]];
    let run = register(true, AT_OR_ABOVE, [vec![Key::Enter, Key::Char('3')], lines.concat()].concat());
    assert_eq!(run.result.names, ["hello", "ab", "abcd"]);
}

#[test]
fn backspace_on_an_empty_line_does_nothing() {
    let (name, _) = name_of([vec![Key::Backspace], chars("a"), vec![Key::Enter]].concat());
    assert_eq!(name, "a");
}

#[test]
fn function_keys_home_and_del_change_nothing() {
    // 1400:03A7 clears the pending scan code before every ReadKey; from the listing, not yet seen on the stand
    let typed = [chars("a"), vec![Key::F(1), Key::F(10), Key::Home, Key::Del, Key::Other(0xC8), Key::Other(0x02)], chars("b"), vec![Key::Enter]].concat();
    let (name, views) = name_of(typed);
    assert_eq!(name, "ab");
    assert_eq!(entry_lines(&views), ["", "a", "a", "a", "a", "a", "a", "a", "ab"]);
}

#[test]
fn an_empty_name_repeats_the_entry_and_each_key_shows_the_line() {
    // 0AB6:1F6A-1F7F; the window is shown before every key read (KOM-98 SPEC 4)
    let (name, views) = name_of([vec![Key::Enter], chars("a"), vec![Key::Enter]].concat());
    assert_eq!(name, "a");
    assert_eq!(entry_lines(&views), ["", "", "a"]);
    // the name first, then «   Приступайте к работе» (0AB6:2005-203E)
    assert_eq!(views.last().unwrap(), &View::Text(Line::named("a", "str_0ab6_1c22")));
}

// ---- Test case 5: the credit ids stay on screen (coordinator's answer Q5) ----

#[test]
fn the_credit_ids_are_shown_and_the_frame_is_drawn_once() {
    let mut presenter = FakePresenter::default();
    let k = [vec![Key::Enter, Key::Char('2'), Key::Enter, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    let mut input = FakeInput::new(keys(&k));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[Draw::Real(random_real_of(AT_OR_ABOVE))]);
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    let sound_on = intro(&mut p, None, 15);
    draw_frame(p.presenter);
    title_and_registration(sound_on, &mut p);
    input.assert_done();
    let v = &presenter.views;
    for id in ["ds_0108", "ds_010f", "ds_0116", "str_0ab6_1b0c", "str_0ab6_1b1c", "str_0ab6_1b2e"] {
        assert!(count(v, id) >= 1, "{id} is not shown");
    }
    for id in ["str_0ab6_0c4b", "str_0ab6_0c55", "ds_011e", "ds_0132", "ds_0136", "ds_016d"] {
        assert_eq!(count(v, id), 1, "{id}: the frame row is drawn once and nothing redraws it");
    }
}

// ---- sound_on gating of rules 8 and 11 (PR-101 B1) ----

/// Milliseconds the clock moves in `title_and_registration` with the intro's `sound_on` and the welcome box's key.
fn elapsed_ms(sound_on: bool, welcome_key: Key) -> u32 {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys(&[vec![welcome_key, Key::Char('1')], chars("a"), vec![Key::Enter]].concat()));
    let mut clock = ScriptedClock::new(t0());
    let watch = clock.clone();
    let mut random = ScriptedRandom::new(&[Draw::Real(random_real_of(AT_OR_ABOVE))]);
    title_and_registration(sound_on, &mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog });
    input.assert_done();
    watch.ms() - t0().second_of_day() * 1000
}

#[test]
fn sound_on_gates_the_siren_the_delay_700_and_the_sweep() {
    // Rule 8: siren 250 × Delay(8) = 2000 if sound_on (0AB6:1D8B-1DC2), then Delay(300) (0AB6:1DC4).
    // Rule 11, for one player: Delay(700) if sound_on (0AB6:1ECA-1EE2); sweep 200 × (Delay(5) + Delay(5)) = 2000 if sound_on
    // (0AB6:1FAC-1FF5); Delay(200) (0AB6:1FF7); Delay(1500) (0AB6:2043). Rule 8 uses the intro's sound_on, rule 11 the box's (rule 9).
    // The welcome box and the count box each click with Delay(2) after their key, whatever sound_on is (0DB6:0AB2-0AC4).
    let clicks = 2 * 2;
    assert_eq!(elapsed_ms(true, Key::Enter), 2000 + 300 + clicks + 700 + 2000 + 200 + 1500);
    assert_eq!(elapsed_ms(false, Key::Enter), 300 + clicks + 700 + 2000 + 200 + 1500);
    assert_eq!(elapsed_ms(true, Key::Del), 2000 + 300 + clicks + 200 + 1500);
    assert_eq!(elapsed_ms(false, Key::Del), 300 + clicks + 200 + 1500);
}

// ---- KOM-135 F2 (R29): the editor keeps only `is_name_char`, as the original drops codes below 20h (1400:03D4) ----

#[test]
fn ukrainian_names_are_stored_unchanged_and_pass_the_readers_rule() {
    for typed in ["Іван", "Ґанок", "Мар’яна", "Марʼяна", "Мар'яна"] {
        let (name, _) = name_of([chars(typed), vec![Key::Enter]].concat());
        assert_eq!(name, typed);
        assert!(domain::high_scores::is_stored_name(&name), "{name:?}");
    }
}

#[test]
fn bidi_invisible_wide_and_emoji_characters_are_dropped_as_typed() {
    // U+202E right-to-left override, U+2066 left-to-right isolate, U+200F right-to-left mark, U+FEFF BOM, a wide letter, an emoji
    for (typed, stored) in [("a\u{202e}b", "ab"), ("\u{2066}x", "x"), ("a\u{200f}b", "ab"), ("\u{feff}Іван", "Іван"), ("a中b", "ab"), ("a😀b", "ab")] {
        let (name, views) = name_of([chars(typed), vec![Key::Enter]].concat());
        assert_eq!(name, stored, "typed {typed:?}");
        assert!(domain::high_scores::is_stored_name(&name), "{name:?}");
        assert!(entry_lines(&views).iter().all(|l| stored.starts_with(l.as_str())), "typed {typed:?}: a dropped character was shown");
    }
}

#[test]
fn a_line_of_dropped_characters_is_empty_and_the_entry_repeats() {
    // 0AB6:1F6A-1F7F: the entry repeats while the name is empty
    let (name, _) = name_of([chars("\u{202e}😀"), vec![Key::Enter], chars("a"), vec![Key::Enter]].concat());
    assert_eq!(name, "a");
}

#[test]
fn dropped_characters_do_not_count_toward_the_126_limit() {
    let (name, _) = name_of([vec![Key::Char('\u{202e}'); 130], chars("x"), vec![Key::Enter]].concat());
    assert_eq!(name, "x");
}

// ---- R36: ⌫ is Del at the two sound reads; digits stay answers in the count box ----

#[test]
fn backspace_as_the_intros_last_key_gives_sound_on_0() {
    assert!(!run_intro(&[Key::Enter, Key::Backspace]).0);
}

#[test]
fn backspace_on_the_welcome_box_gives_sound_on_0() {
    let k = [vec![Key::Backspace, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    assert!(!register(true, AT_OR_ABOVE, k).result.sound_on);
}

/// The count box reads digits as answers and tests no F-key, so `2` is two players, not F2.
#[test]
fn a_digit_in_the_count_box_stays_an_answer() {
    let k = [vec![Key::Enter, Key::Char('2')], chars("a"), vec![Key::Enter], chars("b"), vec![Key::Enter]].concat();
    assert_eq!(register(true, AT_OR_ABOVE, k).result.player_count, 2);
}

// ---- KOM-143: the intro's and registration's tones (`intro-credits.md` rules 2, 5, 6, 8, 11) ----

/// The picture's key, `n` waits with no key, then the key that ends the animation.
fn waits_then_key(n: usize) -> Vec<Entry> {
    let mut script = vec![Entry::Key(Key::Enter)];
    script.extend((0..n).map(|_| Entry::Timeout));
    script.push(Entry::Key(Key::Char('2')));
    script
}

/// The intro on `script` with `music`, its waits and its tones.
fn intro_tones(script: Vec<Entry>, music: Option<&mut app::sound::Music>) -> (bool, Vec<u32>, Vec<Tone>) {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(script);
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[]);
    let mut speaker = FakeSpeaker::default();
    let sound_on = intro(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog }, music, 15);
    input.assert_done();
    (sound_on, input.waits, speaker.tones())
}

/// Rule 2 and 5: ScreenTransition's ungated `Sound(60)` click, then the frames. Each frame waits `Delay(80)` for the key, then
/// letters 4 to 7 sound semitones 1, 3, 5, 3 of octave 3 (C3 D3 E3 D3: 130.81, 146.83, 164.81, 146.83 Hz of equal temperament,
/// rounded) and the others `NoSound`; letter 13 then sounds D5 (587.33 Hz) and waits `Delay(40)`. A key ends the intro with
/// `NoSound` (0AB6:0BC7). The 13th frame's wait takes the key.
#[test]
fn the_intro_frames_play_the_tune() {
    let script = waits_then_key(13);
    let (sound_on, waits, tones) = intro_tones(script, None);
    assert!(sound_on);
    let mut want = vec![Tone::Sound(60), Tone::NoSound, Tone::Sound(131), Tone::Sound(147), Tone::Sound(165), Tone::Sound(147)];
    want.extend([Tone::NoSound; 6]);
    want.extend([Tone::Sound(587), Tone::NoSound, Tone::NoSound, Tone::NoSound]);
    assert_eq!(tones, want);
    assert_eq!(&waits[1..], [vec![80; 10], vec![40], vec![80; 3]].concat());
}

/// Rule 5: the falling note of letter 13 runs D5, D4, D3, D2 (587.33, 293.66, 146.83, 73.42 Hz), then D5 again.
#[test]
fn the_falling_note_steps_down_four_octaves_and_starts_again() {
    // five cycles of 12 frames, each with one extra wait at letter 13
    let script = waits_then_key(65);
    let (_, _, tones) = intro_tones(script, None);
    let falls: Vec<Tone> = tones.into_iter().filter(|t| matches!(t, Tone::Sound(hz) if *hz > 165 || *hz < 100)).skip(1).collect();
    assert_eq!(falls, [587, 294, 147, 73, 587].map(Tone::Sound).iter().filter(|t| **t != Tone::Sound(147)).copied().collect::<Vec<_>>());
}

/// Rule 5 with the music file (`comcase-cmr.md`, Intro): from frame 500 `sound_on` is 0, so nothing sounds and the frames
/// are paced by the records' delays alone: record (53, 55) waits 51, 25 and 6 ms (`3CDD` = 102). Frames 1 to 500 wait 500
/// times 80 ms and 41 times 40 ms (letter 13 at frames 10, 22, …, 490). The last tone is D3 at frame 496 (letter 7); frames
/// 497 to 502 and the end give nine `NoSound`s. Without the file the frames keep their `Delay(80)`.
#[test]
fn from_frame_500_the_music_file_paces_a_silent_intro() {
    let script = waits_then_key(547);
    let mut music = app::sound::Music::from_bytes(&[53, 0x37]).unwrap();
    let (_, waits, tones) = intro_tones(script, Some(&mut music));
    assert_eq!(waits[1..].len(), 548);
    assert_eq!(&waits[1 + 541..], [51, 25, 6, 51, 25, 6, 51]);
    assert_eq!(&tones[tones.len() - 10..], [vec![Tone::Sound(147)], vec![Tone::NoSound; 9]].concat());
    let (_, waits, _) = intro_tones(waits_then_key(547), None);
    assert!(waits[1 + 541..].iter().all(|&w| w == 80 || w == 40));
}

/// R37: ⌫ at the intro's end turns the sound off, and the next sound of registration (the siren) is then not played.
#[test]
fn backspace_at_the_intro_silences_the_siren() {
    let (sound_on, _, _) = intro_tones(vec![Entry::Key(Key::Enter), Entry::Key(Key::Backspace)], None);
    assert!(!sound_on);
    let tones = registration_tones(sound_on, Key::Backspace);
    assert!(!tones.iter().any(|t| matches!(t, Tone::Sound(hz) if *hz != 1000)), "only the boxes' clicks: {tones:?}");
}

fn registration_tones(sound_on: bool, welcome_key: Key) -> Vec<Tone> {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys(&[vec![welcome_key, Key::Char('1')], chars("a"), vec![Key::Enter]].concat()));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[Draw::Real(random_real_of(AT_OR_ABOVE))]);
    let mut speaker = FakeSpeaker::default();
    title_and_registration(sound_on, &mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog });
    input.assert_done();
    speaker.tones()
}

/// Rules 8 and 11 with sound on: the siren 5000 down to 20 Hz then `NoSound`; the two boxes' clicks; `Sound(30)` and its
/// `NoSound`; the name tone `Sound(10)`, which `Crt.Sound` ignores, ended by the first key's `NoSound`; the sweep of 200 pairs
/// (20040 − 100·i, 100·i); `NoSound`. With sound off only the clicks and the ungated `NoSound`s are left.
#[test]
fn registration_sounds_follow_the_listing() {
    let click = [Tone::Sound(1000), Tone::NoSound];
    let siren: Vec<Tone> = (1..=250).map(|i| Tone::Sound(5020 - 20 * i)).collect();
    let sweep: Vec<Tone> = (1..=200).flat_map(|i| [Tone::Sound(20040 - 100 * i), Tone::Sound(100 * i)]).collect();
    let on = [siren, vec![Tone::NoSound], click.repeat(2), vec![Tone::Sound(30), Tone::NoSound, Tone::Sound(10), Tone::NoSound], sweep, vec![Tone::NoSound]].concat();
    assert_eq!(registration_tones(true, Key::Enter), on);
    let off = [vec![Tone::NoSound], click.repeat(2), vec![Tone::NoSound; 3]].concat();
    assert_eq!(registration_tones(false, Key::Del), off);
}

/// Rule 11: each empty entry raises the name tone by 10 Hz: `Sound(10)`, `Sound(20)`, `Sound(30)` (0AB6:1F10-1F22, 0AB6:1F6A).
#[test]
fn each_empty_name_raises_the_tone() {
    let k = [vec![Key::Enter, Key::Char('1'), Key::Enter, Key::Enter], chars("a"), vec![Key::Enter]].concat();
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys(&k));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[Draw::Real(random_real_of(AT_OR_ABOVE))]);
    let mut speaker = FakeSpeaker::default();
    title_and_registration(true, &mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog });
    // after the siren, whose 250 steps pass through 40 and 20 Hz, and before the sweep, which ends at 40 Hz
    let names: Vec<Tone> = speaker.tones()[250..].iter().copied().filter(|t| matches!(t, Tone::Sound(10 | 20 | 30 | 40))).take(4).collect();
    assert_eq!(names, [Tone::Sound(30), Tone::Sound(10), Tone::Sound(20), Tone::Sound(30)], "the window's 30 Hz, then three tries");
}

/// SPEC 3: without the music file the frame counter, the Word DS:4874, wraps after 65535 frames (about 91 min of idle intro)
/// as the original's does (0AB6:0B6D), and the intro goes on. 71000 waits cover more than 65536 frames (13 waits per 12).
#[test]
fn the_frame_counter_wraps_without_the_music_file() {
    let (sound_on, waits, _) = intro_tones(waits_then_key(71_000), None);
    assert!(sound_on);
    assert_eq!(waits.len(), 71_002);
}

/// QUAL 5: the name tone's counter is the byte DS:468C (0AB6:1F6A), so after 255 empty entries it wraps: `Sound(2550)`, then
/// `Sound(0)`, then `Sound(10)`.
#[test]
fn the_name_tone_counter_wraps_at_256() {
    let k = [vec![Key::Enter, Key::Char('1')], vec![Key::Enter; 256], chars("a"), vec![Key::Enter]].concat();
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys(&k));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[Draw::Real(random_real_of(AT_OR_ABOVE))]);
    let mut speaker = FakeSpeaker::default();
    title_and_registration(true, &mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog });
    input.assert_done();
    let tones = speaker.tones();
    let sweep = tones.iter().position(|t| *t == Tone::Sound(19940)).unwrap();
    let window = tones.iter().position(|t| *t == Tone::Sound(30)).unwrap();
    let tries: Vec<Tone> = tones[window + 1..sweep].iter().copied().filter(|t| *t != Tone::NoSound).collect();
    // tries 1 to 255, then the byte wraps: 0 for the 256th entry, then 1 for the 257th, the name
    assert_eq!(tries.len(), 257);
    assert_eq!(&tries[253..], [Tone::Sound(2540), Tone::Sound(2550), Tone::Sound(0), Tone::Sound(10)]);
}

/// Rules 2 to 6 as views (KOM-232): the picture, boxes 1 to 7 (« Rada », « (c) », « 1991 », then four with the empty title
/// `str_0ab6_084c`, 0AB6:08EB), the banner's 15 steps, each frame's letter lit and then redrawn in colour 0 (0AB6:0A79,
/// 0AB6:0B93), and after the key the closing boxes 10 down to 1 (0AB6:0BE4-0C2A). The third frame's wait takes the key.
#[test]
fn the_intro_draws_every_box_the_banner_steps_the_letters_and_the_closing_boxes() {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(waits_then_key(2));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[]);
    intro(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog }, None, 15);
    input.assert_done();
    let mut want = vec![View::Text(Line::msg("img_0ab6_205b"))];
    let titles = ["ds_0108", "ds_010f", "ds_0116", "str_0ab6_084c", "str_0ab6_084c", "str_0ab6_084c", "str_0ab6_084c"];
    want.extend((1..=7).zip(titles).map(|(i, t)| View::IntroBox { i, title: Line::msg(t) }));
    want.extend((1..=15).map(View::IntroBanner));
    for letter in [4, 5] {
        want.extend([View::IntroLetter { letter, lit: true }, View::IntroLetter { letter, lit: false }]);
    }
    want.push(View::IntroLetter { letter: 6, lit: true });
    want.extend((1..=10).rev().map(View::IntroBoxClose));
    assert_eq!(presenter.views, want);
}

/// The translated banner (`spec/departures.md`, Translated banner): with the uk «    КОМЕРСАНТ» (13 characters) the slide-in
/// runs only the steps that write a letter, 3 to 15, each with its `Delay(100)`, and the letter loop runs over letters 4 to 13,
/// so no frame lights nothing. Letter 13 keeps its falling note and `Delay(40)`.
#[test]
fn a_shorter_banner_has_no_empty_steps_or_dark_frames() {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(waits_then_key(11));
    let mut clock = FakeClock::new(t0());
    let mut random = ScriptedRandom::new(&[]);
    let mut speaker = FakeSpeaker::default();
    intro(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog }, None, 13);
    input.assert_done();
    let steps: Vec<u8> = presenter.views.iter().filter_map(|v| if let View::IntroBanner(i) = v { Some(*i) } else { None }).collect();
    assert_eq!(steps, (3..=15).collect::<Vec<_>>());
    let lit: Vec<u8> = presenter.views.iter().filter_map(|v| match v {
        View::IntroLetter { letter, lit: true } => Some(*letter),
        _ => None,
    }).collect();
    assert_eq!(lit, [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 4]);
    assert_eq!(&input.waits[1..], [vec![80; 10], vec![40], vec![80]].concat());
    assert_eq!(clock.slept.iter().filter(|&&ms| ms == 100).count(), 13);
}
