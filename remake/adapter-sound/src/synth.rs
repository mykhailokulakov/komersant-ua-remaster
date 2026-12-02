//! The PC speaker in samples, with no audio device: Crt's `Sound` and `NoSound` as events, rendered as a square wave at the
//! timer's real pitch, each event at its own sample (events on one sample: only the last sounds).
use std::collections::VecDeque;
use std::time::Duration;

/// The timer's input clock as `Crt.Sound` divides it: `0x1234DD` (1400:02CC).
pub const PIT_HZ: u32 = 0x1234DD;
/// Events the player holds at once. It is allocated before the stream starts, so the audio thread never allocates (QUAL 6).
/// 8192: the loss siren keeps every sweep's last pitch in a take of under 300 ms of game time (KOM-228; see `push_newest`).
pub const QUEUE: usize = 8192;
/// The square wave's level; a full-scale square is far louder than the Mac's other sounds.
pub const AMPLITUDE: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// `Crt.Sound(hz)`
    Sound(u16),
    NoSound,
}

/// The divisor `Crt.Sound` writes to the timer, or `None` for 18 Hz or less, where it returns and the speaker keeps what it
/// was doing (1400:02CF-02D4).
pub fn divisor(hz: u16) -> Option<u16> {
    (hz > 18).then(|| (PIT_HZ / u32::from(hz)) as u16)
}

/// A square wave that `Event`s switch on, retune and switch off.
pub struct Synth {
    rate: f64,
    /// cycles per sample; `None` is silence
    step: Option<f64>,
    phase: f64,
}

impl Synth {
    pub fn new(sample_rate: u32) -> Self {
        Synth { rate: f64::from(sample_rate), step: None, phase: 0.0 }
    }

    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Sound(hz) => {
                if let Some(d) = divisor(hz) {
                    if self.step.is_none() {
                        self.phase = 0.0;
                    }
                    self.step = Some(f64::from(PIT_HZ) / f64::from(d) / self.rate);
                }
            }
            Event::NoSound => self.step = None,
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        match self.step {
            // a tone above half the sample rate cannot be drawn and would fold down into a false low tone
            Some(step) if step < 0.5 => {
                let level = if self.phase < 0.5 { AMPLITUDE } else { -AMPLITUDE };
                self.phase = (self.phase + step).fract();
                level
            }
            _ => 0.0,
        }
    }
}

/// Queues `event` at `at` and never grows `queue` past its capacity, so the audio thread never allocates (QUAL 6). A `Sound` of
/// 18 Hz or less changes nothing and is not queued. An event at the same time as the last one queued replaces it, since only
/// the last of them sounds. A full queue makes room by dropping its oldest `Sound`, so the newest event is always queued and
/// a sweep's last pitch and its `NoSound` keep their order (KOM-228).
// shortcut: a take of more than QUEUE events loses its oldest pitches. The densest run, the loss siren, is 2001 `Sound`s and
// a `NoSound` (2002 events) every 60 ms; s sweeps in one take keep every last pitch while 2002 * s - QUEUE <= 2000, so 8192
// holds 5 sweeps, a take of under 300 ms: three 4096-frame buffers (two missed takes) are 279 ms at 44.1 kHz, 256 ms at
// 48 kHz. Raise QUEUE if a denser run, a longer buffer or more missed takes come
pub fn push_newest<T: PartialEq>(queue: &mut VecDeque<(T, Event)>, at: T, event: Event) {
    if matches!(event, Event::Sound(hz) if divisor(hz).is_none()) {
        return;
    }
    if let Some(last) = queue.back_mut().filter(|last| last.0 == at) {
        *last = (at, event);
        return;
    }
    if queue.len() == queue.capacity() {
        let oldest = queue.iter().position(|&(_, e)| matches!(e, Event::Sound(_))).unwrap_or(0);
        queue.remove(oldest);
    }
    queue.push_back((at, event));
}

/// The events waiting for their sample, and the count of samples rendered so far.
pub struct Player {
    synth: Synth,
    rate: u32,
    queue: VecDeque<(u64, Event)>,
    rendered: u64,
    latency: u64,
}

impl Player {
    /// `latency` is how far behind the game the sound runs: long enough that every event reaches the device before its sample.
    pub fn new(sample_rate: u32, latency: Duration) -> Self {
        Player { synth: Synth::new(sample_rate), rate: sample_rate, queue: VecDeque::with_capacity(QUEUE), rendered: 0, latency: 0 }.with_latency(latency)
    }

    fn with_latency(mut self, latency: Duration) -> Self {
        self.latency = self.frames(latency);
        self
    }

    /// Raises the latency to at least `frames` samples, and never lowers it, so no queued event moves backwards.
    pub fn at_least(&mut self, frames: u64) {
        self.latency = self.latency.max(frames);
    }

    /// Queues an event the game made `age` ago, at `latency - age` samples after the next sample to render. An event too old
    /// for that plays at once; none plays before an event queued earlier.
    pub fn schedule(&mut self, event: Event, age: Duration) {
        let at = (self.rendered + self.latency).saturating_sub(self.frames(age)).max(self.rendered);
        let at = self.queue.back().map_or(at, |&(last, _)| at.max(last));
        push_newest(&mut self.queue, at, event);
    }

    /// Fills `out`, `channels` samples per frame, all channels the same.
    pub fn render(&mut self, out: &mut [f32], channels: usize) {
        for frame in out.chunks_mut(channels.max(1)) {
            while let Some(&(_, event)) = self.queue.front().filter(|(at, _)| *at <= self.rendered) {
                self.synth.apply(event);
                self.queue.pop_front();
            }
            frame.fill(self.synth.next_sample());
            self.rendered += 1;
        }
    }

    fn frames(&self, d: Duration) -> u64 {
        (d.as_secs_f64() * f64::from(self.rate)) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;
    const A: f32 = AMPLITUDE;

    fn rendered(events: &[(Duration, Event)], samples: usize) -> Vec<f32> {
        let mut p = Player::new(RATE, Duration::ZERO);
        let mut out = vec![0.0; samples];
        for &(at, e) in events {
            // an event `at` after the start, with no latency, is one whose age is negative: model it by rendering up to it
            let n = (at.as_secs_f64() * f64::from(RATE)) as usize - p.rendered as usize;
            let start = p.rendered as usize;
            p.render(&mut out[start..start + n], 1);
            p.schedule(e, Duration::ZERO);
        }
        let start = p.rendered as usize;
        p.render(&mut out[start..], 1);
        out
    }

    /// `Crt.Sound` divides 1193181 by the pitch: 1000 Hz is divisor 1193, 18 Hz and below are ignored, 19 Hz is 62799.
    #[test]
    fn divisor_is_crt_sounds() {
        assert_eq!((divisor(1000), divisor(18), divisor(0), divisor(19)), (Some(1193), None, None, Some(62799)));
    }

    /// The box click, `Sound(1000)` for 2 ms at 48 kHz: 1193181 / 1193 = 1000.15 Hz, a half period of 23.996 samples, so the
    /// level flips at samples 24, 48 and 72 and the tone stops at sample 96.
    #[test]
    fn a_2_ms_click_is_two_cycles_of_1000_hz() {
        let out = rendered(&[(Duration::ZERO, Event::Sound(1000)), (Duration::from_millis(2), Event::NoSound)], 120);
        assert!(out[0..24].iter().all(|&s| s == A));
        assert!(out[24..48].iter().all(|&s| s == -A));
        assert!(out[48..72].iter().all(|&s| s == A));
        assert!(out[72..96].iter().all(|&s| s == -A));
        assert!(out[96..].iter().all(|&s| s == 0.0));
    }

    /// `Sound(10)` leaves a running tone as it was, and leaves silence silent.
    #[test]
    fn sound_of_18_hz_or_less_changes_nothing() {
        let out = rendered(&[(Duration::ZERO, Event::Sound(10))], 48);
        assert!(out.iter().all(|&s| s == 0.0));
        let out = rendered(&[(Duration::ZERO, Event::Sound(1000)), (Duration::from_millis(1), Event::Sound(10))], 96);
        assert_eq!(&out[24..72], &[[-A; 24], [A; 24]].concat()[..], "still 1000 Hz after the Sound(10)");
    }

    /// A tone above half the sample rate is silence: 5000 Hz at 8 kHz.
    #[test]
    fn a_tone_above_half_the_rate_is_silent() {
        let mut p = Player::new(8_000, Duration::ZERO);
        p.schedule(Event::Sound(5000), Duration::ZERO);
        let mut out = [1.0; 16];
        p.render(&mut out, 1);
        assert_eq!(out, [0.0; 16]);
    }

    /// An event lands `latency - age` samples on, every channel gets the same sample, and an old event plays at once without
    /// passing one queued before it.
    #[test]
    fn an_event_lands_at_latency_less_its_age() {
        let mut p = Player::new(RATE, Duration::from_millis(10)); // 480 samples
        p.schedule(Event::Sound(1000), Duration::from_millis(4)); // at 480 - 192 = 288
        let mut out = vec![9.0; 2 * 300];
        p.render(&mut out, 2);
        assert!(out[..2 * 288].iter().all(|&s| s == 0.0));
        assert_eq!(&out[2 * 288..], &[A; 24][..], "the tone from sample 288 on both channels");
        p.schedule(Event::NoSound, Duration::from_millis(50)); // too old: at once, sample 300
        p.schedule(Event::Sound(1000), Duration::ZERO); // at 300 + 480 = 780
        p.schedule(Event::NoSound, Duration::from_millis(50)); // too old: not before the Sound, so on its sample, replacing it
        assert_eq!(p.queue, [(300, Event::NoSound), (780, Event::NoSound)]);
        let mut out = vec![9.0; 1];
        p.render(&mut out, 1);
        assert_eq!(out, [0.0]);
    }

    /// QUAL 6, KOM-228: a full queue keeps its capacity, so `render` never allocates; it makes room by dropping its oldest
    /// `Sound`, so a `NoSound` never takes the place of a `Sound` still to play.
    #[test]
    fn a_full_queue_drops_its_oldest_sound_and_never_grows() {
        let mut q = VecDeque::with_capacity(QUEUE);
        let capacity = q.capacity();
        push_newest(&mut q, 0, Event::NoSound);
        (1..capacity).for_each(|t| push_newest(&mut q, t, Event::Sound(1000)));
        push_newest(&mut q, capacity, Event::NoSound);
        assert_eq!((q.len(), q.capacity()), (capacity, capacity));
        assert_eq!((q[0], q[1]), ((0, Event::NoSound), (2, Event::Sound(1000))), "the Sound at 1 is the one dropped");
        assert_eq!(q[capacity - 2], (capacity - 1, Event::Sound(1000)), "the last Sound stays");
        assert_eq!(q.back(), Some(&(capacity, Event::NoSound)));
    }

    /// KOM-159 r2 QUAL 3, KOM-286: the game's last call is `NoSound`, so after a full queue drops an event the speaker is
    /// silent, whether the event dropped is (a) a `Sound` or (b) a `NoSound`, from a queue that holds only `NoSound`s.
    #[test]
    fn a_full_queue_never_leaves_a_tone_on() {
        let after_a_drop = |before: Event| {
            let mut q = VecDeque::with_capacity(QUEUE);
            let capacity = q.capacity();
            (0..capacity).for_each(|t| push_newest(&mut q, t, before));
            push_newest(&mut q, capacity, Event::NoSound);
            let mut synth = Synth::new(RATE);
            synth.apply(Event::Sound(1000));
            q.into_iter().for_each(|(_, e)| synth.apply(e));
            synth.next_sample()
        };
        assert_eq!(after_a_drop(Event::Sound(1000)), 0.0, "(a) a Sound dropped");
        assert_eq!(after_a_drop(Event::NoSound), 0.0, "(b) a NoSound dropped");
    }

    /// KOM-228: an event at the time of the last one replaces it, and a `Sound` of 18 Hz or less, which changes nothing, takes
    /// no place and replaces nothing.
    #[test]
    fn only_an_event_that_can_sound_takes_a_place() {
        let mut q = VecDeque::with_capacity(QUEUE);
        push_newest(&mut q, 5, Event::Sound(1000));
        push_newest(&mut q, 5, Event::Sound(2000));
        push_newest(&mut q, 5, Event::Sound(18));
        push_newest(&mut q, 6, Event::Sound(0));
        assert_eq!(q, [(5, Event::Sound(2000))]);
    }

    /// Renders `ms` milliseconds at 48 kHz, one channel.
    fn play(p: &mut Player, ms: usize) -> Vec<f32> {
        let mut out = vec![9.0; ms * 48];
        p.render(&mut out, 1);
        out
    }

    /// KOM-228: the loss siren (0DB6:3851-388F) sends `Sound(500)` to `Sound(2500)` at one instant and `NoSound` 20 ms later.
    /// Through a 30 ms latency it must sound as `Sound(2500)` alone for 20 ms, then silence; the expected samples come from a
    /// player that is given only those two events.
    #[test]
    fn the_siren_plays_2500_hz_then_silence() {
        let siren = |hzs: &mut dyn Iterator<Item = u16>| {
            let mut p = Player::new(RATE, Duration::from_millis(30));
            hzs.for_each(|hz| p.schedule(Event::Sound(hz), Duration::ZERO));
            let mut out = play(&mut p, 20);
            p.schedule(Event::NoSound, Duration::ZERO);
            out.extend(play(&mut p, 100));
            out
        };
        let (heard, expected) = (siren(&mut (500..=2500)), siren(&mut [2500].into_iter()));
        assert!(heard[..1440].iter().chain(&heard[2400..]).all(|&s| s == 0.0), "silent before the latency and after NoSound");
        assert!(heard[1440..2400].iter().all(|&s| s.abs() == A), "a tone from 30 ms to 50 ms");
        assert!(heard == expected, "the same samples as Sound(2500) alone");
    }

    /// The game and the audio thread as `CpalOutput` joins them: `events`, stamped in game time, go through the channel's
    /// `push_newest`; each callback of `buf` frames at `rate` raises the latency to two buffers, drains the channel into the
    /// player unless it is one of `missed` failed `try_lock`s after each take, and renders. One second is rendered.
    fn through_the_channel(events: &[(Duration, Event)], rate: u32, buf: usize, missed: usize) -> Vec<f32> {
        let mut channel = VecDeque::with_capacity(QUEUE);
        let mut p = Player::new(rate, Duration::from_millis(30));
        let mut out = vec![9.0; rate as usize / buf * buf];
        let mut next = events.iter().peekable();
        for (n, frames) in out.chunks_mut(buf).enumerate() {
            let now = Duration::from_nanos((n * buf) as u64 * 1_000_000_000 / u64::from(rate));
            while let Some(&(at, event)) = next.next_if(|(at, _)| *at <= now) {
                push_newest(&mut channel, at, event);
            }
            p.at_least(2 * buf as u64);
            if n % (missed + 1) == 0 {
                channel.drain(..).for_each(|(at, event)| p.schedule(event, now - at));
            }
            p.render(frames, 1);
        }
        out
    }

    /// Ten cycles of the loss siren (0DB6:3851-388F): `Sound(500)` to `Sound(2500)`, each call 1 ns after the last, `NoSound`
    /// 20 ms later, the next sweep 60 ms after the last. A cycle starts 10 µs into a sample, so a sweep's 2 µs fall in one.
    fn siren(sweep: impl Fn(u64) -> Vec<(u64, u16)>) -> Vec<(Duration, Event)> {
        (0..10u64)
            .flat_map(|c| {
                let start = c * 60_000_000 + 10_000;
                let mut cycle: Vec<_> = sweep(start).into_iter().map(|(t, hz)| (Duration::from_nanos(t), Event::Sound(hz))).collect();
                cycle.push((Duration::from_nanos(start + 2000 + 20_000_000), Event::NoSound));
                cycle
            })
            .collect()
    }

    /// KOM-228 review rounds 1 and 2: at 44.1 and 48 kHz, at every device buffer size, with no missed take or one or two
    /// after each take, the siren through the channel and the player sounds as `Sound(2500)` alone at the sweep's last stamp,
    /// then `NoSound`. With at most one missed take each event plays at its stamp plus the latency, so the reference holds
    /// 10 cycles of 20 ms of tone (counted by hand: 8820 samples at 44.1 kHz, 9600 at 48 kHz), and every 40 ms gap.
    #[test]
    fn the_siren_through_the_channel_keeps_its_last_pitch_and_gaps() {
        let heard = siren(|start| (0..=2000).map(|k| (start + k, 500 + k as u16)).collect());
        let alone = siren(|start| vec![(start + 2000, 2500)]);
        for (rate, tone) in [(44_100, 8820), (48_000, 9600)] {
            for buf in [512, 1024, 2048, 4096] {
                for missed in 0..=2 {
                    let case = format!("{rate} Hz, {buf} frames, {missed} missed");
                    let expected = through_the_channel(&alone, rate, buf, missed);
                    let counted = expected.iter().filter(|&&s| s != 0.0).count();
                    if missed < 2 {
                        assert_eq!(counted, tone, "{case}: the reference");
                    }
                    assert!(through_the_channel(&heard, rate, buf, missed) == expected, "{case}: not Sound(2500) then NoSound");
                }
            }
        }
    }

    /// Latency only grows, so an event already queued keeps its sample.
    #[test]
    fn latency_never_shrinks() {
        let mut p = Player::new(RATE, Duration::from_millis(10));
        p.at_least(100);
        assert_eq!(p.latency, 480);
        p.at_least(1024);
        assert_eq!(p.latency, 1024);
    }
}
