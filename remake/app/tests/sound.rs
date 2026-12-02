//! KOM-143: the shared tones of `app::sound`: `PlayNote`'s pitches, tunes, and the `COMCASE.CMR` decoding
//! (`spec/comcase-cmr.md`), checked against the shipped file in `original/` (read only).
mod support;
use app::bankruptcy::Ports;
use app::sound::{note_hz, play_music_step, Music, MusicNote};
use app::ports::Timestamp;
use support::*;

fn shipped() -> Vec<u8> {
    std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../original/COMCASE.CMR")).unwrap()
}

/// `Round(note_freq[o] × semitone_ratio[s])` is equal temperament from C1 = 32.7032 Hz: C3 130.81, A4 440.00, B5 987.77,
/// C9 8372.02, and semitone 13 reads the zero bytes after the table, a rest.
#[test]
fn note_hz_is_equal_temperament_from_c1() {
    assert_eq!((note_hz(3, 1), note_hz(4, 10), note_hz(5, 12), note_hz(9, 1), note_hz(4, 13)), (131, 440, 988, 8372, 0));
}

/// `comcase-cmr.md` § What the shipped file contains: the first eight records decode to 165, 147, 139, 147, 175, 196, 175
/// and 165 Hz, with `3CDD` = 102 except the fifth (410), and `3CDC` = Round(2^3 × 0.8) = 6 (or Round(2^1 × 0.8) = 2 for the
/// fifth, b1 = 25 = 0x19).
#[test]
fn the_shipped_file_starts_with_its_musical_line() {
    let mut m = Music::from_bytes(&shipped()).unwrap();
    let notes: Vec<MusicNote> = (0..8).map(|_| m.next_note()).collect();
    let hz: Vec<u16> = notes.iter().map(|n| n.hz).collect();
    assert_eq!(hz, [165, 147, 139, 147, 175, 196, 175, 165]);
    assert_eq!(notes[0], MusicNote { hz: 165, tone_ms: 51, rest_ms: 25, tail_ms: 6 });
    assert_eq!(notes[4], MusicNote { hz: 175, tone_ms: 205, rest_ms: 102, tail_ms: 2 });
}

/// One pass of the 790 records holds about 80.7 s of tone and rest delays, and the file then plays again from its start.
#[test]
fn one_pass_is_80_7_seconds_and_the_file_loops() {
    let bytes = shipped();
    let mut m = Music::from_bytes(&bytes).unwrap();
    let first = m.next_note();
    let ms: u32 = (1..790).map(|_| m.next_note()).chain([first]).map(|n| n.tone_ms + n.rest_ms + n.tail_ms).sum();
    assert_eq!((ms + 50) / 100, 807);
    assert_eq!(m.next_note(), first, "record 791 is record 1");
}

/// Four records of the shipped file use semitone 13 (`b0 = 133`, `b1 = 7`): rests of `3CDD` = 102.
#[test]
fn semitone_13_is_a_rest() {
    let mut m = Music::from_bytes(&[133, 7]).unwrap();
    assert_eq!(m.next_note(), MusicNote { hz: 0, tone_ms: 51, rest_ms: 25, tail_ms: 1 });
    assert_eq!(shipped().chunks(2).filter(|r| r == &[133, 7]).count(), 4);
}

/// KOM-143 SPEC 2: only an empty file or one with an odd byte at the end is no music.
#[test]
fn only_an_empty_or_odd_file_is_no_music() {
    for bad in [&[53, 0x37, 1][..], &[], &[7]] {
        assert_eq!(Music::from_bytes(bad), None, "{bad:?}");
    }
    assert!(Music::from_bytes(&[50, 0x37, 3, 0x37, 143, 0x37, 53, 0xFF]).is_some(), "every record the original reads");
}

/// SPEC 1: DS:3CDC is a byte, so 2^h wraps to 0 from h = 8 and the tail is `Delay(0)` (0DB6:557D-5584): b1 = 80h gives tail 0
/// (and length Round(0.8) = 1: tone 0, rest 0); F7h gives tail 0 and the length of nibble 7 (102: 51 and 25); 70h, the
/// largest that fits, gives Round(128 × 0.8) = 102.
#[test]
fn a_tail_nibble_of_8_or_more_is_no_tail() {
    let note = |b1| Music::from_bytes(&[53, b1]).unwrap().next_note();
    assert_eq!(note(0x80), MusicNote { hz: 165, tone_ms: 0, rest_ms: 0, tail_ms: 0 });
    assert_eq!(note(0xF7), MusicNote { hz: 165, tone_ms: 51, rest_ms: 25, tail_ms: 0 });
    assert_eq!(note(0x77).tail_ms, 102);
}

/// A length nibble of 15 is 2^15 = -32768 as an Integer (`cwd`, 0DB6:55CF-55FB): Round(-26214.4) = -26214; `idiv` by 2 and 4
/// gives -13107 and -6553, which `Delay` takes as the Words 52429 and 58983.
#[test]
fn a_length_nibble_of_15_is_the_originals_negative_word() {
    let mut m = Music::from_bytes(&[53, 0x0F]).unwrap();
    assert_eq!(m.next_note(), MusicNote { hz: 165, tone_ms: 52429, rest_ms: 58983, tail_ms: 1 });
}

/// SPEC 2 departure: octave 0, semitone 0 and semitone 14 or more would read memory outside the note tables; such a record is
/// silent (hz 0, which `Crt.Sound` ignores) for its length.
#[test]
fn a_record_outside_the_tables_is_silent_for_its_length() {
    for b0 in [50, 3, 143, 255] {
        assert_eq!(Music::from_bytes(&[b0, 0x37]).unwrap().next_note(), MusicNote { hz: 0, tone_ms: 51, rest_ms: 25, tail_ms: 6 }, "b0 = {b0}");
    }
}

/// `PlayMusicStep` (0DB6:54D3): the tone only with `sound_on` (0DB6:55FE), then `Delay(51)`, `NoSound`, `Delay(25)`, `Delay(6)`.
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

/// SPEC 7: a note's tone runs for its length: `PlayNote(1, 5, 2)` sounds 41 Hz at t, stops at t + 200 ms, and a `Pause(50)`
/// follows before the next note (0DB6:194F).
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

/// `OpenMusicFile` again at game start (0AB6:0D5B): after the intro has read records, the game reads the file from its first
/// record; the colour phase is not the file's and stays.
#[test]
fn rewind_reads_the_file_from_its_first_record() {
    let mut m = Music::from_bytes(&[53, 0x37, 33, 0x37, 23, 0x37]).unwrap();
    m.colour_phase = 5;
    (m.next_note(), m.next_note());
    m.rewind();
    assert_eq!((m.next_note().hz, m.colour_phase), (165, 5));
}
