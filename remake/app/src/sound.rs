use crate::bankruptcy::Ports;
use crate::ports::View;
use alloc::vec::Vec;
use domain::real48::Real48;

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
const LENGTH_FACTOR: (u16, u16, u16) = (0xCD80, 0xCCCC, 0x4CCC);

fn note_freq(octave: u8) -> Real48 {
    Real48::from_bytes([0x85 + octave, 0x16, 0x86, 0x12, 0xD0, 0x02])
}

pub fn note_hz(octave: u8, semitone: u8) -> u16 {
    let ratio = Real48::from_bytes(SEMITONE_RATIO[usize::from(semitone) - 1]);
    note_freq(octave).mul(ratio).and_then(Real48::round).map_or(0, |n| n as u16)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Note(u8, u8, u8),
    Pause(u32),
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MusicNote {
    pub hz: u16,
    pub tone_ms: u32,
    pub rest_ms: u32,
    pub tail_ms: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Music {
    records: Vec<[u8; 2]>,
    next: usize,
    pub colour_phase: u8,
}

impl Music {
    pub fn from_bytes(bytes: &[u8]) -> Option<Music> {
        let (records, rest) = bytes.as_chunks::<2>();
        (rest.is_empty() && !records.is_empty()).then(|| Music { records: records.to_vec(), next: 0, colour_phase: 0 })
    }

    pub fn next_note(&mut self) -> MusicNote {
        decode(self.next_record())
    }

    fn next_record(&mut self) -> [u8; 2] {
        let record = self.records[self.next];
        self.next = (self.next + 1) % self.records.len();
        record
    }

    pub fn rewind(&mut self) {
        self.next = 0;
    }
}

fn decode([b0, b1]: [u8; 2]) -> MusicNote {
    let (octave, semitone) = (b0 % 10, b0 / 10);
    let in_tables = (1..=OCTAVES).contains(&octave) && (1..=SEMITONES).contains(&semitone);
    let hz = if in_tables { note_hz(octave, semitone) } else { 0 };
    let tail = scaled(i32::from((1u16 << (b1 >> 4)) as u8)) as u8;
    let length = length(b1);
    MusicNote { hz, tone_ms: u32::from((length / 2) as u16), rest_ms: u32::from((length / 4) as u16), tail_ms: u32::from(tail) }
}

fn length(b1: u8) -> i16 {
    scaled(i32::from((1u16 << (b1 & 0xF)) as i16)) as i16
}

fn scaled(x: i32) -> u16 {
    let (ax, bx, dx) = LENGTH_FACTOR;
    Real48::from_i32(x).mul(Real48::from_regs(ax, bx, dx)).and_then(Real48::round).map_or(0, |n| n as u16)
}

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
