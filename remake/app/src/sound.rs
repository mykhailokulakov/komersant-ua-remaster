//! The tones the use cases share: `PlayNote` (0DB6:194F), tunes of notes and pauses, and the `COMCASE.CMR` music
//! (`spec/comcase-cmr.md`). Tones go to `Speaker`, `Delay`s to `Clock::sleep` (`spec/departures.md`, Delays).
use crate::bankruptcy::Ports;
use crate::ports::View;
use alloc::vec::Vec;
use domain::real48::Real48;

/// `semitone_ratio[1..12]` (DS:1C8A, `spec/ds-typed-constants.md` table 40), then the zero bytes at DS:1CD2 that index 13
/// reads (a rest).
const SEMITONE_RATIO: [[u8; 6]; 13] = [
    [0x81, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x81, 0xCC, 0x96, 0x7C, 0x9C, 0x07],
    [0x81, 0x3F, 0x1E, 0xD6, 0xAC, 0x0F],
    [0x81, 0x8E, 0x51, 0xF0, 0x37, 0x18],
    [0x81, 0x6C, 0xCC, 0x17, 0x45, 0x21],
    [0x81, 0x87, 0x47, 0x08, 0xDC, 0x2A],
    [0x81, 0xFA, 0x33, 0xF3, 0x04, 0x35],
    [0x81, 0x47, 0xBB, 0x86, 0xC8, 0x3F],
    [0x81, 0xEB, 0x29, 0xF5, 0x2F, 0x4B],
    [0x81, 0xD7, 0xCA, 0xFC, 0x44, 0x57],
    [0x81, 0x76, 0x3A, 0xF0, 0x11, 0x64],
    [0x81, 0x81, 0x38, 0xBF, 0xA1, 0x71],
    [0; 6],
];
const OCTAVES: u8 = 9;
const SEMITONES: u8 = 13;
/// The Real48 0.8 of the record lengths (0DB6:559B, 0DB6:55E8).
const LENGTH_FACTOR: (u16, u16, u16) = (0xCD80, 0xCCCC, 0x4CCC);

/// `note_freq[octave]` (DS:1C54, table 39): C1 to C9, one mantissa with the exponents 86h to 8Eh.
fn note_freq(octave: u8) -> Real48 {
    Real48::from_bytes([0x85 + octave, 0x16, 0x86, 0x12, 0xD0, 0x02])
}

/// `Round(note_freq[octave] * semitone_ratio[semitone])`, the low word `Crt.Sound` takes; octave 1 to 9, semitone 1 to 13.
pub fn note_hz(octave: u8, semitone: u8) -> u16 {
    let ratio = Real48::from_bytes(SEMITONE_RATIO[usize::from(semitone) - 1]);
    // the tables are fixed and their products stay below 16000, so neither step can fail
    note_freq(octave).mul(ratio).and_then(Real48::round).map_or(0, |n| n as u16)
}

/// One step of a tune: `PlayNote(octave, semitone, units)` or a `Delay(ms)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Note(u8, u8, u8),
    Pause(u32),
}

/// `PlayNote` (0DB6:194F): `Sound`, `Delay(units * 100)`, `NoSound`.
pub fn play_note(p: &mut Ports, octave: u8, semitone: u8, units: u8) {
    p.speaker.sound(note_hz(octave, semitone));
    p.clock.sleep(u32::from(units) * 100);
    p.speaker.no_sound();
}

pub fn play_tune(p: &mut Ports, tune: &[Step]) {
    for &step in tune {
        match step {
            Step::Note(octave, semitone, units) => play_note(p, octave, semitone, units),
            Step::Pause(ms) => p.clock.sleep(ms),
        }
    }
}

/// One `COMCASE.CMR` record decoded (`spec/comcase-cmr.md` § Format): the tone, then `NoSound`, then two silent waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MusicNote {
    pub hz: u16,
    /// `DS:3CDD div 2`
    pub tone_ms: u32,
    /// `DS:3CDD div 4`
    pub rest_ms: u32,
    /// `DS:3CDC`
    pub tail_ms: u32,
}

/// The music file's records and the next one to read: game state, as R22.4 has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Music {
    records: Vec<[u8; 2]>,
    next: usize,
    /// `colour_phase` DS:4696: `PlayMusicStep` steps it in the restaurant; the visit clears it (`spec/restaurant.md` R2).
    pub colour_phase: u8,
}

impl Music {
    /// The file's bytes as two-byte records; `None` for an empty file or one with an odd byte at the end (KOM-143 SPEC 2).
    pub fn from_bytes(bytes: &[u8]) -> Option<Music> {
        let (records, rest) = bytes.as_chunks::<2>();
        (rest.is_empty() && !records.is_empty()).then(|| Music { records: records.to_vec(), next: 0, colour_phase: 0 })
    }

    /// `PlayMusicStep`'s read (0DB6:54D3): the next record, from the start again after the last (0DB6:54E7-551E).
    pub fn next_note(&mut self) -> MusicNote {
        decode(self.next_record())
    }

    fn next_record(&mut self) -> [u8; 2] {
        let record = self.records[self.next];
        self.next = (self.next + 1) % self.records.len();
        record
    }

    /// `OpenMusicFile` again (0AB6:0D5B at game start): the file is read from its first record.
    pub fn rewind(&mut self) {
        self.next = 0;
    }
}

fn decode([b0, b1]: [u8; 2]) -> MusicNote {
    let (octave, semitone) = (b0 % 10, b0 / 10); // orig: 0DB6:5544-5552
    // departure (KOM-143 SPEC 2): an index outside the tables reads unrelated memory in the original; that record is silent
    let in_tables = (1..=OCTAVES).contains(&octave) && (1..=SEMITONES).contains(&semitone);
    let hz = if in_tables { note_hz(octave, semitone) } else { 0 }; // orig: 0DB6:55FE-564C
    // DS:3CDC is a byte: 2^h is doubled in it and wraps to 0 from h = 8 (0DB6:557D-5584), then Round(x * 0.8) (0DB6:558F-55AE)
    let tail = scaled(i32::from((1u16 << (b1 >> 4)) as u8)) as u8;
    let length = length(b1);
    MusicNote { hz, tone_ms: u32::from((length / 2) as u16), rest_ms: u32::from((length / 4) as u16), tail_ms: u32::from(tail) }
}

/// DS:3CDD, a word read as an Integer (`cwd`): 2^15 is -32768 (0DB6:55CF-55FB), and its `div`s are `idiv` (0DB6:575C-5777).
fn length(b1: u8) -> i16 {
    scaled(i32::from((1u16 << (b1 & 0xF)) as i16)) as i16
}

/// `Round(x * 0.8)`, kept to its low word as the original stores it.
fn scaled(x: i32) -> u16 {
    let (ax, bx, dx) = LENGTH_FACTOR;
    // |x| is at most 32768, so the product cannot fail
    Real48::from_i32(x).mul(Real48::from_regs(ax, bx, dx)).and_then(Real48::round).map_or(0, |n| n as u16)
}

/// `PlayMusicStep` (0DB6:54D3): the next note, sounded only when `sound_on` (0DB6:55FE); the colours only while
/// `restaurant_active` (DS:469C, 0DB6:5651); then `Delay(3CDD div 2)`, `NoSound`, `Delay(3CDD div 4)`, `Delay(3CDC)`
/// (0DB6:575C-578D).
pub fn play_music_step(p: &mut Ports, music: &mut Music, sound_on: bool, restaurant_active: bool) {
    let record = music.next_record();
    let note = decode(record);
    if sound_on {
        p.speaker.sound(note.hz);
    }
    if restaurant_active {
        colours(p, &mut music.colour_phase, record);
    }
    p.clock.sleep(note.tone_ms);
    p.speaker.no_sound();
    p.clock.sleep(note.rest_ms);
    p.clock.sleep(note.tail_ms);
}

/// The Color Music spots of one note (`spec/comcase-cmr.md` rule 2): the phase steps and wraps at 16 (0DB6:565B-566B);
/// `c := (phase + semitone) mod 10` paints row `c` (0DB6:5670-56F7) and, as 13 if it is 7 (0DB6:56AA-56B1), bounds the
/// column draw; then `3CDD idiv 8` passes (its low byte, 0DB6:56FC-570D) of `Random(8)`, `Random(c)`, `Random(4)`,
/// `Random(octave)` (0DB6:5717-5751).
fn colours(p: &mut Ports, phase: &mut u8, [b0, b1]: [u8; 2]) {
    let (octave, semitone) = (b0 % 10, b0 / 10);
    *phase = (*phase + 1) % 16;
    let colour = (*phase + semitone) % 10;
    let bound = if colour == 7 { 13 } else { colour };
    let passes = (length(b1) / 8) as u8;
    let spots = (0..passes)
        .map(|_| {
            let x = p.random.random(8) + p.random.random(u16::from(bound)) + 1;
            let y = p.random.random(4) + p.random.random(u16::from(octave)) + 1;
            (x as u8, y as u8)
        })
        .collect();
    p.presenter.show(View::MusicColours { colour, spots });
}
