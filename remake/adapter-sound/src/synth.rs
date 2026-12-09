use std::collections::VecDeque;
use std::time::Duration;

pub const PIT_HZ: u32 = 0x1234DD;
pub const QUEUE: usize = 8192;
pub const AMPLITUDE: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Sound(u16),
    NoSound,
}

pub fn divisor(hz: u16) -> Option<u16> {
    (hz > 18).then(|| (PIT_HZ / u32::from(hz)) as u16)
}

pub struct Synth {
    rate: f64,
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
            Some(step) if step < 0.5 => {
                let level = if self.phase < 0.5 { AMPLITUDE } else { -AMPLITUDE };
                self.phase = (self.phase + step).fract();
                level
            }
            _ => 0.0,
        }
    }
}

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

pub struct Player {
    synth: Synth,
    rate: u32,
    queue: VecDeque<(u64, Event)>,
    rendered: u64,
    latency: u64,
}

impl Player {
    pub fn new(sample_rate: u32, latency: Duration) -> Self {
        Player { synth: Synth::new(sample_rate), rate: sample_rate, queue: VecDeque::with_capacity(QUEUE), rendered: 0, latency: 0 }.with_latency(latency)
    }

    fn with_latency(mut self, latency: Duration) -> Self {
        self.latency = self.frames(latency);
        self
    }

    pub fn at_least(&mut self, frames: u64) {
        self.latency = self.latency.max(frames);
    }

    pub fn schedule(&mut self, event: Event, age: Duration) {
        let at = (self.rendered + self.latency).saturating_sub(self.frames(age)).max(self.rendered);
        let at = self.queue.back().map_or(at, |&(last, _)| at.max(last));
        push_newest(&mut self.queue, at, event);
    }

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
            let n = (at.as_secs_f64() * f64::from(RATE)) as usize - p.rendered as usize;
            let start = p.rendered as usize;
            p.render(&mut out[start..start + n], 1);
            p.schedule(e, Duration::ZERO);
        }
        let start = p.rendered as usize;
        p.render(&mut out[start..], 1);
        out
    }

    #[test]
    fn divisor_is_crt_sounds() {
        assert_eq!((divisor(1000), divisor(18), divisor(0), divisor(19)), (Some(1193), None, None, Some(62799)));
    }

    #[test]
    fn a_2_ms_click_is_two_cycles_of_1000_hz() {
        let out = rendered(&[(Duration::ZERO, Event::Sound(1000)), (Duration::from_millis(2), Event::NoSound)], 120);
        assert!(out[0..24].iter().all(|&s| s == A));
        assert!(out[24..48].iter().all(|&s| s == -A));
        assert!(out[48..72].iter().all(|&s| s == A));
        assert!(out[72..96].iter().all(|&s| s == -A));
        assert!(out[96..].iter().all(|&s| s == 0.0));
    }

    #[test]
    fn sound_of_18_hz_or_less_changes_nothing() {
        let out = rendered(&[(Duration::ZERO, Event::Sound(10))], 48);
        assert!(out.iter().all(|&s| s == 0.0));
        let out = rendered(&[(Duration::ZERO, Event::Sound(1000)), (Duration::from_millis(1), Event::Sound(10))], 96);
        assert_eq!(&out[24..72], &[[-A; 24], [A; 24]].concat()[..], "still 1000 Hz after the Sound(10)");
    }

    #[test]
    fn a_tone_above_half_the_rate_is_silent() {
        let mut p = Player::new(8_000, Duration::ZERO);
        p.schedule(Event::Sound(5000), Duration::ZERO);
        let mut out = [1.0; 16];
        p.render(&mut out, 1);
        assert_eq!(out, [0.0; 16]);
    }

    #[test]
    fn an_event_lands_at_latency_less_its_age() {
        let mut p = Player::new(RATE, Duration::from_millis(10));
        p.schedule(Event::Sound(1000), Duration::from_millis(4));
        let mut out = vec![9.0; 2 * 300];
        p.render(&mut out, 2);
        assert!(out[..2 * 288].iter().all(|&s| s == 0.0));
        assert_eq!(&out[2 * 288..], &[A; 24][..], "the tone from sample 288 on both channels");
        p.schedule(Event::NoSound, Duration::from_millis(50));
        p.schedule(Event::Sound(1000), Duration::ZERO);
        p.schedule(Event::NoSound, Duration::from_millis(50));
        assert_eq!(p.queue, [(300, Event::NoSound), (780, Event::NoSound)]);
        let mut out = vec![9.0; 1];
        p.render(&mut out, 1);
        assert_eq!(out, [0.0]);
    }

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

    #[test]
    fn only_an_event_that_can_sound_takes_a_place() {
        let mut q = VecDeque::with_capacity(QUEUE);
        push_newest(&mut q, 5, Event::Sound(1000));
        push_newest(&mut q, 5, Event::Sound(2000));
        push_newest(&mut q, 5, Event::Sound(18));
        push_newest(&mut q, 6, Event::Sound(0));
        assert_eq!(q, [(5, Event::Sound(2000))]);
    }

    fn play(p: &mut Player, ms: usize) -> Vec<f32> {
        let mut out = vec![9.0; ms * 48];
        p.render(&mut out, 1);
        out
    }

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

    #[test]
    fn latency_never_shrinks() {
        let mut p = Player::new(RATE, Duration::from_millis(10));
        p.at_least(100);
        assert_eq!(p.latency, 480);
        p.at_least(1024);
        assert_eq!(p.latency, 1024);
    }
}
