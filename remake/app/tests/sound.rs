mod support;
use app::bankruptcy::Ports;
use app::sound::{note_hz, play_music_step, Music, MusicNote};
use app::ports::Timestamp;
use support::*;

fn shipped() -> Vec<u8> {
    std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/rada-1991/COMCASE.CMR")).unwrap()
}

#[test]
fn note_hz_is_equal_temperament_from_c1() {
    assert_eq!((note_hz(3, 1), note_hz(4, 10), note_hz(5, 12), note_hz(9, 1), note_hz(4, 13)), (131, 440, 988, 8372, 0));
}

#[test]
fn the_shipped_file_starts_with_its_musical_line() {
    let mut m = Music::from_bytes(&shipped()).unwrap();
    let notes: Vec<MusicNote> = (0..8).map(|_| m.next_note()).collect();
    let hz: Vec<u16> = notes.iter().map(|n| n.hz).collect();
    assert_eq!(hz, [165, 147, 139, 147, 175, 196, 175, 165]);
    assert_eq!(notes[0], MusicNote { hz: 165, tone_ms: 51, rest_ms: 25, tail_ms: 6 });
    assert_eq!(notes[4], MusicNote { hz: 175, tone_ms: 205, rest_ms: 102, tail_ms: 2 });
}

#[test]
fn one_pass_is_80_7_seconds_and_the_file_loops() {
    let bytes = shipped();
    let mut m = Music::from_bytes(&bytes).unwrap();
    let first = m.next_note();
    let ms: u32 = (1..790).map(|_| m.next_note()).chain([first]).map(|n| n.tone_ms + n.rest_ms + n.tail_ms).sum();
    assert_eq!((ms + 50) / 100, 807);
    assert_eq!(m.next_note(), first, "record 791 is record 1");
}

#[test]
fn semitone_13_is_a_rest() {
    let mut m = Music::from_bytes(&[133, 7]).unwrap();
    assert_eq!(m.next_note(), MusicNote { hz: 0, tone_ms: 51, rest_ms: 25, tail_ms: 1 });
    assert_eq!(shipped().chunks(2).filter(|r| r == &[133, 7]).count(), 4);
}

#[test]
fn only_an_empty_or_odd_file_is_no_music() {
    for bad in [&[53, 0x37, 1][..], &[], &[7]] {
        assert_eq!(Music::from_bytes(bad), None, "{bad:?}");
    }
    assert!(Music::from_bytes(&[50, 0x37, 3, 0x37, 143, 0x37, 53, 0xFF]).is_some(), "every record the original reads");
}

#[test]
fn a_tail_nibble_of_8_or_more_is_no_tail() {
    let note = |b1| Music::from_bytes(&[53, b1]).unwrap().next_note();
    assert_eq!(note(0x80), MusicNote { hz: 165, tone_ms: 0, rest_ms: 0, tail_ms: 0 });
    assert_eq!(note(0xF7), MusicNote { hz: 165, tone_ms: 51, rest_ms: 25, tail_ms: 0 });
    assert_eq!(note(0x77).tail_ms, 102);
}

#[test]
fn a_length_nibble_of_15_is_the_originals_negative_word() {
    let mut m = Music::from_bytes(&[53, 0x0F]).unwrap();
    assert_eq!(m.next_note(), MusicNote { hz: 165, tone_ms: 52429, rest_ms: 58983, tail_ms: 1 });
}

#[test]
fn a_record_outside_the_tables_is_silent_for_its_length() {
    for b0 in [50, 3, 143, 255] {
        assert_eq!(Music::from_bytes(&[b0, 0x37]).unwrap().next_note(), MusicNote { hz: 0, tone_ms: 51, rest_ms: 25, tail_ms: 6 }, "b0 = {b0}");
    }
}

#[test]
fn a_music_step_sounds_only_with_sound_on() {
    for sound_on in [true, false] {
        let mut presenter = FakePresenter::default();
        let mut input = FakeInput::new(vec![]);
        let mut clock = FakeClock::new(Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 });
        let mut random = ScriptedRandom::new(&[]);
        let mut speaker = FakeSpeaker::default();
        let mut m = Music::from_bytes(&[53, 0x37]).unwrap();
        play_music_step(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog }, &mut m, sound_on, false);
        let tone = if sound_on { vec![Tone::Sound(165)] } else { vec![] };
        assert_eq!((speaker.tones(), clock.slept), ([tone, vec![Tone::NoSound]].concat(), vec![51, 25, 6]));
    }
}

#[test]
fn a_note_sounds_for_its_length_then_stops() {
    let start = Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 0 };
    let mut clock = ScriptedClock::new(start);
    let t0 = clock.ms();
    let mut speaker = FakeSpeaker::timed(&clock);
    let (mut presenter, mut input, mut random) = (FakePresenter::default(), FakeInput::new(vec![]), ScriptedRandom::new(&[]));
    let tune = [app::sound::Step::Note(1, 5, 2), app::sound::Step::Pause(50), app::sound::Step::Note(1, 1, 8)];
    app::sound::play_tune(&mut Ports { presenter: &mut presenter, input: &mut input, clock: &mut clock, random: &mut random, speaker: &mut speaker, log: &mut app::ports::NoLog }, &tune);
    let at: Vec<(u32, Tone)> = speaker.calls.iter().map(|&(ms, t)| (ms - t0, t)).collect();
    assert_eq!(at, [(0, Tone::Sound(41)), (200, Tone::NoSound), (250, Tone::Sound(33)), (1050, Tone::NoSound)]);
}

#[test]
fn rewind_reads_the_file_from_its_first_record() {
    let mut m = Music::from_bytes(&[53, 0x37, 33, 0x37, 23, 0x37]).unwrap();
    m.colour_phase = 5;
    (m.next_note(), m.next_note());
    m.rewind();
    assert_eq!((m.next_note().hz, m.colour_phase), (165, 5));
}
