mod support;
use app::bankruptcy::Ports;
use app::ports::*;
use app::registration::{draw_frame, intro, title_and_registration, Registration};
use support::*;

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

fn start(sound_on: bool, seed: u32, k: Vec<Key>) -> (Option<Registration>, FakePresenter) {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys(&k));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[Draw::Real(random_real_of(seed))]);
    let mut p = Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut FakeSpeaker::default(), log: &mut app::ports::NoLog };
    let result = title_and_registration(sound_on, &mut p);
    input.assert_done();
    (result, presenter)
}

fn register(sound_on: bool, seed: u32, k: Vec<Key>) -> Run {
    let (result, presenter) = start(sound_on, seed, k);
    Run { presenter, result: result.expect("the players registered") }
}

fn ids(views: &[View]) -> Vec<&'static str> {
    flat_ids(views)
}

fn count(views: &[View], id: &str) -> usize {
    flat_ids(views).iter().filter(|i| **i == id).count()
}

fn name_of(typed: Vec<Key>) -> (String, Vec<View>) {
    let k = [vec![Key::Enter, Key::Char('1')], typed].concat();
    let run = register(true, AT_OR_ABOVE, k);
    (run.result.names[0].clone(), run.presenter.views)
}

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


#[test]
fn del_as_the_second_key_gives_sound_on_0() {
    assert!(!run_intro(&[Key::Enter, Key::Del]).0);
    assert!(run_intro(&[Key::Enter, Key::Char('2')]).0);
    assert!(run_intro(&[Key::Other(0xC8), Key::Other(0x01)]).0);
}

#[test]
fn del_on_the_welcome_box_gives_sound_on_0() {
    let k = [vec![Key::Del, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    assert!(!register(true, AT_OR_ABOVE, k).result.sound_on);
    let k = [vec![Key::Enter, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    assert!(register(false, AT_OR_ABOVE, k).result.sound_on);
}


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


#[test]
fn keys_6_0_7_8_repeat_the_count_box_and_consume_no_draw() {
    let k = [vec![Key::Enter], chars("60781"), chars("a"), vec![Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!(count(&run.presenter.views, "str_0ab6_1b88"), 5);
    assert_eq!(run.result.player_count, 1);
}


fn quit_boxes(views: &[View]) -> usize {
    let quit = View::MessageBox { title: Line::msg("str_0000_5a5a"), text: Line::msg("rmk_quit_start") };
    views.iter().filter(|v| **v == quit).count()
}

#[test]
fn esc_at_the_count_asks_and_1_or_y_quits() {
    for yes in ['1', 'Y'] {
        let (result, presenter) = start(true, AT_OR_ABOVE, vec![Key::Enter, Key::Esc, Key::Char(yes)]);
        assert!(result.is_none(), "{yes}: a confirmed quit registers nobody");
        assert_eq!(quit_boxes(&presenter.views), 1);
        assert_eq!(count(&presenter.views, "str_0ab6_1bc2"), 0, "{yes}: no name window");
    }
}

#[test]
fn esc_at_the_count_then_another_key_asks_the_count_again() {
    let k = [vec![Key::Enter, Key::Esc, Key::Char('2'), Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!(quit_boxes(&run.presenter.views), 1);
    assert_eq!(count(&run.presenter.views, "str_0ab6_1b88"), 2, "the count box, then again after the declined quit");
    assert_eq!((run.result.player_count, run.result.names.clone()), (1, vec!["a".to_string()]), "the 2 declined the quit, it was no count");
}

#[test]
fn esc_at_a_name_goes_back_to_the_count() {
    let k = [vec![Key::Enter, Key::Char('2')], chars("ab"), vec![Key::Enter], chars("c"), vec![Key::Esc, Key::Char('1')], chars("d"), vec![Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!((run.result.player_count, run.result.names.clone()), (1, vec!["d".to_string()]));
    let v = &run.presenter.views;
    assert_eq!((count(v, "str_0ab6_1b88"), count(v, "str_0ab6_1a6c"), count(v, "str_0ab6_1bc2")), (2, 2, 3));
    assert_eq!(quit_boxes(v), 0, "Esc at a name asks nothing");
    let back = v.iter().rposition(|v| *v == View::Text(Line::msg("str_0ab6_1a6c"))).unwrap();
    let count_box = v.iter().rposition(|v| *v == View::MessageBox { title: Line::msg("str_0ab6_1b7c"), text: Line::msg("str_0ab6_1b88") }).unwrap();
    assert!(back < count_box, "the notice is drawn again before the count box, so no name window stays on screen");
}

#[test]
fn each_player_registers_in_turn() {
    let k = [vec![Key::Enter, Key::Char('2')], chars("ab"), vec![Key::Enter], chars("cd"), vec![Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!((run.result.player_count, run.result.names.clone()), (2, vec!["ab".to_string(), "cd".to_string()]));
    let players = params_of(&run.presenter.views, "str_0ab6_1bcb");
    assert_eq!(players, [vec![Param::Int(1)], vec![Param::Int(2)]]);
}


#[test]
fn the_name_window_takes_10_letters() {
    let (name, _) = name_of([chars("abcdefghijkl"), vec![Key::Enter]].concat());
    assert_eq!(name, "abcdefghij");
}

#[test]
fn the_line_holds_126_characters() {
    let (name, views) = name_of([vec![Key::Char('x'); 130], vec![Key::Enter]].concat());
    assert_eq!(name, "xxxxxxxxxx");
    assert_eq!(entry_lines(&views).last().unwrap().len(), 126);
}

#[test]
fn backspace_erases_one() {
    let (name, _) = name_of([chars("abx"), vec![Key::Backspace], chars("c"), vec![Key::Enter]].concat());
    assert_eq!(name, "abc");
}

#[test]
fn ctrl_s_erases_one_ctrl_a_the_line_and_ctrl_z_nothing() {
    let (name, _) = name_of([chars("a"), vec![Key::Other(0x01)], chars("b"), vec![Key::Enter]].concat());
    assert_eq!(name, "b");
    let (name, _) = name_of([chars("abx"), vec![Key::Other(0x13)], chars("c"), vec![Key::Other(0x1A), Key::Enter]].concat());
    assert_eq!(name, "abc");
}

#[test]
fn ctrl_backspace_erases_nothing() {
    let (name, _) = name_of([chars("ab"), vec![Key::Other(0x7F)], chars("c"), vec![Key::Enter]].concat());
    assert_eq!(name, "abc");
}

#[test]
fn ctrl_d_and_ctrl_f_re_type_from_the_buffer() {
    let (name, _) = name_of([chars("abc"), vec![Key::Backspace, Key::Backspace, Key::Other(0x04), Key::Enter]].concat());
    assert_eq!(name, "ab");
    let (name, _) = name_of([chars("abc"), vec![Key::Other(0x01), Key::Other(0x06), Key::Enter]].concat());
    assert_eq!(name, "abc");
    let k = [vec![Key::Enter, Key::Char('2')], chars("hello"), vec![Key::Enter], chars("j"), vec![Key::Other(0x06), Key::Other(0x06), Key::Enter]].concat();
    let run = register(true, AT_OR_ABOVE, k);
    assert_eq!(run.result.names, ["hello", "jello"]);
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
    let typed = [chars("a"), vec![Key::F(1), Key::F(10), Key::Home, Key::Del, Key::Other(0xC8), Key::Other(0x02)], chars("b"), vec![Key::Enter]].concat();
    let (name, views) = name_of(typed);
    assert_eq!(name, "ab");
    assert_eq!(entry_lines(&views), ["", "a", "a", "a", "a", "a", "a", "a", "ab"]);
}

#[test]
fn an_empty_name_repeats_the_entry_and_each_key_shows_the_line() {
    let (name, views) = name_of([vec![Key::Enter], chars("a"), vec![Key::Enter]].concat());
    assert_eq!(name, "a");
    assert_eq!(entry_lines(&views), ["", "", "a"]);
    assert_eq!(views.last().unwrap(), &View::Text(Line::named("a", "str_0ab6_1c22")));
}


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
    let clicks = 2 * 2;
    assert_eq!(elapsed_ms(true, Key::Enter), 2000 + 300 + clicks + 700 + 2000 + 200 + 1500);
    assert_eq!(elapsed_ms(false, Key::Enter), 300 + clicks + 700 + 2000 + 200 + 1500);
    assert_eq!(elapsed_ms(true, Key::Del), 2000 + 300 + clicks + 200 + 1500);
    assert_eq!(elapsed_ms(false, Key::Del), 300 + clicks + 200 + 1500);
}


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
    for (typed, stored) in [("a\u{202e}b", "ab"), ("\u{2066}x", "x"), ("a\u{200f}b", "ab"), ("\u{feff}Іван", "Іван"), ("a中b", "ab"), ("a😀b", "ab")] {
        let (name, views) = name_of([chars(typed), vec![Key::Enter]].concat());
        assert_eq!(name, stored, "typed {typed:?}");
        assert!(domain::high_scores::is_stored_name(&name), "{name:?}");
        assert!(entry_lines(&views).iter().all(|l| stored.starts_with(l.as_str())), "typed {typed:?}: a dropped character was shown");
    }
}

#[test]
fn a_line_of_dropped_characters_is_empty_and_the_entry_repeats() {
    let (name, _) = name_of([chars("\u{202e}😀"), vec![Key::Enter], chars("a"), vec![Key::Enter]].concat());
    assert_eq!(name, "a");
}

#[test]
fn dropped_characters_do_not_count_toward_the_126_limit() {
    let (name, _) = name_of([vec![Key::Char('\u{202e}'); 130], chars("x"), vec![Key::Enter]].concat());
    assert_eq!(name, "x");
}


#[test]
fn backspace_as_the_intros_last_key_gives_sound_on_0() {
    assert!(!run_intro(&[Key::Enter, Key::Backspace]).0);
}

#[test]
fn backspace_on_the_welcome_box_gives_sound_on_0() {
    let k = [vec![Key::Backspace, Key::Char('1')], chars("a"), vec![Key::Enter]].concat();
    assert!(!register(true, AT_OR_ABOVE, k).result.sound_on);
}

#[test]
fn a_digit_in_the_count_box_stays_an_answer() {
    let k = [vec![Key::Enter, Key::Char('2')], chars("a"), vec![Key::Enter], chars("b"), vec![Key::Enter]].concat();
    assert_eq!(register(true, AT_OR_ABOVE, k).result.player_count, 2);
}


fn waits_then_key(n: usize) -> Vec<Entry> {
    let mut script = vec![Entry::Key(Key::Enter)];
    script.extend((0..n).map(|_| Entry::Timeout));
    script.push(Entry::Key(Key::Char('2')));
    script
}

fn frame_sleeps(slept: &[u32], banner_steps: usize) -> &[u32] {
    &slept[1 + 12 * 2 + 1 + banner_steps..]
}

fn intro_tones(script: Vec<Entry>, music: Option<&mut app::sound::Music>) -> (bool, Vec<u32>, Vec<Tone>) {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(script);
    let mut clock = FakeClock::new(t0());
    let mut random = ScriptedRandom::new(&[]);
    let mut speaker = FakeSpeaker::default();
    let sound_on = intro(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog }, music, 15);
    input.assert_done();
    (sound_on, frame_sleeps(&clock.slept, 15).to_vec(), speaker.tones())
}

#[test]
fn the_intro_frames_play_the_tune() {
    let script = waits_then_key(11);
    let (sound_on, waits, tones) = intro_tones(script, None);
    assert!(sound_on);
    let mut want = vec![Tone::Sound(60), Tone::NoSound, Tone::Sound(131), Tone::Sound(147), Tone::Sound(165), Tone::Sound(147)];
    want.extend([Tone::NoSound; 6]);
    want.extend([Tone::Sound(587), Tone::NoSound, Tone::NoSound, Tone::NoSound, Tone::On(true)]);
    assert_eq!(tones, want);
    assert_eq!(waits, [vec![80; 10], vec![40], vec![80; 2]].concat());
}

#[test]
fn the_falling_note_steps_down_four_octaves_and_starts_again() {
    let script = waits_then_key(60);
    let (_, _, tones) = intro_tones(script, None);
    let falls: Vec<Tone> = tones.into_iter().filter(|t| matches!(t, Tone::Sound(hz) if *hz > 165 || *hz < 100)).skip(1).collect();
    assert_eq!(falls, [587, 294, 147, 73, 587].map(Tone::Sound).iter().filter(|t| **t != Tone::Sound(147)).copied().collect::<Vec<_>>());
}

#[test]
fn from_frame_500_the_music_file_paces_a_silent_intro() {
    let script = waits_then_key(501);
    let mut music = app::sound::Music::from_bytes(&[53, 0x37]).unwrap();
    let (_, waits, tones) = intro_tones(script, Some(&mut music));
    assert_eq!(waits.len(), 541 + 9);
    assert_eq!(&waits[541..], [51, 25, 6, 51, 25, 6, 51, 25, 6]);
    assert_eq!(&tones[tones.len() - 12..], [vec![Tone::Sound(147)], vec![Tone::NoSound; 10], vec![Tone::On(true)]].concat());
    let (_, waits, _) = intro_tones(waits_then_key(501), None);
    assert!(waits[541..].iter().all(|&w| w == 80 || w == 40));
}

#[test]
fn backspace_at_the_intro_silences_the_siren() {
    let (sound_on, _, intro) = intro_tones(vec![Entry::Key(Key::Enter), Entry::Key(Key::Backspace)], None);
    assert!(!sound_on);
    assert_eq!(intro.last(), Some(&Tone::On(false)), "{intro:?}");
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

#[test]
fn registration_sounds_follow_the_listing() {
    let click = [Tone::Sound(1000), Tone::NoSound];
    let siren: Vec<Tone> = (1..=250).map(|i| Tone::Sound(5020 - 20 * i)).collect();
    let sweep: Vec<Tone> = (1..=200).flat_map(|i| [Tone::Sound(20040 - 100 * i), Tone::Sound(100 * i)]).collect();
    let on = [siren, vec![Tone::NoSound], click.to_vec(), vec![Tone::On(true)], click.to_vec(), vec![Tone::Sound(30), Tone::NoSound, Tone::Sound(10), Tone::NoSound], sweep, vec![Tone::NoSound]].concat();
    assert_eq!(registration_tones(true, Key::Enter), on);
    let off = [vec![Tone::NoSound], click.to_vec(), vec![Tone::On(false)], click.to_vec(), vec![Tone::NoSound; 3]].concat();
    assert_eq!(registration_tones(false, Key::Del), off);
}

#[test]
fn each_empty_name_raises_the_tone() {
    let k = [vec![Key::Enter, Key::Char('1'), Key::Enter, Key::Enter], chars("a"), vec![Key::Enter]].concat();
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(keys(&k));
    let mut clock = ScriptedClock::new(t0());
    let mut random = ScriptedRandom::new(&[Draw::Real(random_real_of(AT_OR_ABOVE))]);
    let mut speaker = FakeSpeaker::default();
    title_and_registration(true, &mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog });
    let names: Vec<Tone> = speaker.tones()[250..].iter().copied().filter(|t| matches!(t, Tone::Sound(10 | 20 | 30 | 40))).take(4).collect();
    assert_eq!(names, [Tone::Sound(30), Tone::Sound(10), Tone::Sound(20), Tone::Sound(30)], "the window's 30 Hz, then three tries");
}

#[test]
fn the_frame_counter_wraps_without_the_music_file() {
    let (sound_on, waits, _) = intro_tones(waits_then_key(71_000), None);
    assert!(sound_on);
    assert_eq!(waits.iter().filter(|&&ms| ms == 80).count(), 71_001);
}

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
    assert_eq!(tries.len(), 257);
    assert_eq!(&tries[253..], [Tone::Sound(2540), Tone::Sound(2550), Tone::Sound(0), Tone::Sound(10)]);
}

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
    for letter in [4, 5, 6] {
        want.extend([View::IntroLetter { letter, lit: true }, View::IntroLetter { letter, lit: false }]);
    }
    want.extend((1..=10).rev().map(View::IntroBoxClose));
    assert_eq!(presenter.views, want);
}

#[test]
fn a_shorter_banner_has_no_empty_steps_or_dark_frames() {
    let mut presenter = FakePresenter::default();
    let mut input = FakeInput::new(waits_then_key(10));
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
    assert_eq!(frame_sleeps(&clock.slept, 13), [vec![80; 10], vec![40], vec![80]].concat());
    assert_eq!(clock.slept.iter().filter(|&&ms| ms == 100).count(), 13);
}
