//! `Speaker` on the Mac's audio (KOM-143, R34): the original's PC-speaker tones as square waves through cpal's default output
//! device. A call stamps the time and returns at once; the audio thread plays each event at its own sample (only the last of
//! one sample sounds), a fixed latency later, so a 2 ms click inside one device buffer still sounds.
pub mod synth;

use app::ports::Speaker;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::ErrorKind;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::time::{Duration, Instant};
use synth::{push_newest, Event, Player, QUEUE};

/// The least delay between the game and its sound; the audio thread raises it to two device buffers.
const LATENCY: Duration = Duration::from_millis(30);

/// A stream's health, which its error callback sets on the audio thread.
const HEALTHY: u8 = 0;
const REOPEN: u8 = 1;
const FAILED: u8 = 2;

/// What a stream error asks of the speaker (review round 1, QUAL 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovery {
    /// The stream plays on: a glitch, or no real-time priority.
    Ignore,
    /// The device changed or went away: open the default output again, once.
    Reopen,
    /// The stream is gone for good: use the fallback.
    Fallback,
}

pub fn recovery(kind: ErrorKind) -> Recovery {
    match kind {
        ErrorKind::Xrun | ErrorKind::RealtimeDenied => Recovery::Ignore,
        ErrorKind::DeviceChanged | ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated => Recovery::Reopen,
        _ => Recovery::Fallback,
    }
}

/// Records a stream error in `health`; a fallback is never undone by a later reopen request.
pub fn note_error(health: &AtomicU8, kind: ErrorKind) {
    match recovery(kind) {
        Recovery::Ignore => {}
        Recovery::Reopen => {
            let _ = health.compare_exchange(HEALTHY, REOPEN, Ordering::Relaxed, Ordering::Relaxed);
        }
        Recovery::Fallback => health.store(FAILED, Ordering::Relaxed),
    }
}

/// An open output: where the speaker's events go.
pub trait Output {
    fn send(&mut self, at: Instant, event: Event);
    /// One line for the probe: the format and how many buffers the device has asked for.
    fn describe(&self) -> String;
}

/// Opens an output whose errors are noted in the given health.
pub type Opener = Box<dyn FnMut(Arc<AtomicU8>) -> Result<Box<dyn Output>, String>>;

/// The speaker on an output. After a device change or loss it opens the output again, once; if that fails, or on any other
/// error that stops the stream, it hands every call to `fallback`.
pub struct PcSpeaker {
    output: Option<Box<dyn Output>>,
    health: Arc<AtomicU8>,
    open: Opener,
    fallback: Box<dyn Speaker>,
}

impl PcSpeaker {
    /// Opens the default output device, or says why it cannot: no device, or one that does not take f32 samples.
    pub fn open(fallback: Box<dyn Speaker>) -> Result<PcSpeaker, String> {
        Self::with_opener(Box::new(|health| CpalOutput::open(health).map(|o| Box::new(o) as Box<dyn Output>)), fallback)
    }

    /// The speaker on outputs that `open` makes: the seam the tests use in place of a device.
    pub fn with_opener(mut open: Opener, fallback: Box<dyn Speaker>) -> Result<PcSpeaker, String> {
        let health = Arc::new(AtomicU8::new(HEALTHY));
        let output = open(health.clone())?;
        Ok(PcSpeaker { output: Some(output), health, open, fallback })
    }

    pub fn failed(&self) -> bool {
        self.health.load(Ordering::Relaxed) == FAILED
    }

    pub fn describe(&self) -> String {
        self.output.as_ref().map_or_else(|| "no output".into(), |o| o.describe())
    }

    fn reopen(&mut self) {
        self.output = None; // the old stream stops before the new one starts
        self.health = Arc::new(AtomicU8::new(HEALTHY));
        match (self.open)(self.health.clone()) {
            Ok(output) => self.output = Some(output),
            Err(_) => self.health.store(FAILED, Ordering::Relaxed),
        }
    }

    fn send(&mut self, event: Event) {
        if self.health.load(Ordering::Relaxed) == REOPEN {
            self.reopen();
        }
        let failed = self.failed();
        match self.output.as_mut().filter(|_| !failed) {
            Some(output) => output.send(Instant::now(), event),
            None => match event {
                Event::Sound(hz) => self.fallback.sound(hz),
                Event::NoSound => self.fallback.no_sound(),
            },
        }
    }
}

impl Speaker for PcSpeaker {
    fn sound(&mut self, hz: u16) {
        self.send(Event::Sound(hz));
    }
    fn no_sound(&mut self) {
        self.send(Event::NoSound);
    }
}

/// cpal's stream on the default output device, at f32.
struct CpalOutput {
    events: Arc<Mutex<VecDeque<(Instant, Event)>>>,
    callbacks: Arc<AtomicU64>,
    sample_rate: u32,
    channels: u16,
    _stream: cpal::Stream,
}

impl CpalOutput {
    fn open(health: Arc<AtomicU8>) -> Result<CpalOutput, String> {
        let device = cpal::default_host().default_output_device().ok_or("no default output device")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        if supported.sample_format() != cpal::SampleFormat::F32 {
            return Err(format!("the device takes {:?} samples, not f32", supported.sample_format()));
        }
        let config = supported.config();
        let (sample_rate, channels) = (config.sample_rate, config.channels);
        // allocated here and never grown (`push_newest`), so the audio thread allocates nothing (QUAL 6)
        let events = Arc::new(Mutex::new(VecDeque::with_capacity(QUEUE)));
        let received = events.clone();
        let callbacks = Arc::new(AtomicU64::new(0));
        let mut player = Player::new(sample_rate, LATENCY);
        let counted = callbacks.clone();
        let data = move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let now = Instant::now();
            player.at_least(2 * (out.len() / usize::from(channels)) as u64);
            // never waits for the game; events it cannot take now wait one callback, inside the two-buffer latency
            // a lock poisoned by a panic still holds whole events (QUAL 17)
            let taken = match received.try_lock() {
                Ok(queue) => Some(queue),
                Err(TryLockError::Poisoned(e)) => Some(e.into_inner()),
                Err(TryLockError::WouldBlock) => None,
            };
            if let Some(mut received) = taken {
                for (at, event) in received.drain(..) {
                    player.schedule(event, now.saturating_duration_since(at));
                }
            }
            player.render(out, usize::from(channels));
            counted.fetch_add(1, Ordering::Relaxed);
        };
        let error = move |e: cpal::Error| note_error(&health, e.kind());
        let stream = device.build_output_stream(config, data, error, None).map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(CpalOutput { events, callbacks, sample_rate, channels, _stream: stream })
    }
}

impl Output for CpalOutput {
    fn send(&mut self, at: Instant, event: Event) {
        push_newest(&mut self.events.lock().unwrap_or_else(PoisonError::into_inner), at, event);
    }
    fn describe(&self) -> String {
        format!("{} Hz, {} channels, {} callbacks", self.sample_rate, self.channels, self.callbacks.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    type Log = Rc<RefCell<Vec<String>>>;

    struct FakeOutput(usize, Log);
    impl Output for FakeOutput {
        fn send(&mut self, _: Instant, event: Event) {
            self.1.borrow_mut().push(format!("output {} {event:?}", self.0));
        }
        fn describe(&self) -> String {
            format!("output {}", self.0)
        }
    }
    struct LogSpeaker(Log);
    impl Speaker for LogSpeaker {
        fn sound(&mut self, hz: u16) {
            self.0.borrow_mut().push(format!("bell {hz}"));
        }
        fn no_sound(&mut self) {
            self.0.borrow_mut().push("bell off".into());
        }
    }

    /// A speaker whose opener succeeds `opens` times, keeping the health of the last output it opened.
    fn speaker(opens: usize, log: &Log) -> (PcSpeaker, Rc<RefCell<Arc<AtomicU8>>>) {
        let last = Rc::new(RefCell::new(Arc::new(AtomicU8::new(0))));
        let (log2, last2) = (log.clone(), last.clone());
        let mut n = 0;
        let open: Opener = Box::new(move |health| {
            n += 1;
            *last2.borrow_mut() = health;
            if n > opens {
                return Err("gone".into());
            }
            Ok(Box::new(FakeOutput(n, log2.clone())))
        });
        (PcSpeaker::with_opener(open, Box::new(LogSpeaker(log.clone()))).unwrap(), last)
    }

    #[test]
    fn errors_map_to_their_recovery() {
        assert_eq!(recovery(ErrorKind::Xrun), Recovery::Ignore);
        assert_eq!(recovery(ErrorKind::RealtimeDenied), Recovery::Ignore);
        assert_eq!(recovery(ErrorKind::DeviceChanged), Recovery::Reopen);
        assert_eq!(recovery(ErrorKind::DeviceNotAvailable), Recovery::Reopen);
        assert_eq!(recovery(ErrorKind::StreamInvalidated), Recovery::Reopen);
        assert_eq!(recovery(ErrorKind::BackendError), Recovery::Fallback);
        assert_eq!(recovery(ErrorKind::Other), Recovery::Fallback);
    }

    /// QUAL 1: an Xrun changes nothing; a device change opens the output again and the next call goes there.
    #[test]
    fn a_device_change_reopens_the_output() {
        let log = Log::default();
        let (mut s, health) = speaker(2, &log);
        note_error(&health.borrow(), ErrorKind::Xrun);
        s.sound(1000);
        note_error(&health.borrow(), ErrorKind::DeviceChanged);
        s.no_sound();
        assert_eq!(*log.borrow(), ["output 1 Sound(1000)", "output 2 NoSound"]);
        assert!(!s.failed());
    }

    /// QUAL 1: a lost device whose reopen fails falls back to the bell, for good.
    #[test]
    fn a_failed_reopen_falls_back_to_the_bell() {
        let log = Log::default();
        let (mut s, health) = speaker(1, &log);
        note_error(&health.borrow(), ErrorKind::DeviceNotAvailable);
        s.sound(1000);
        s.no_sound();
        assert_eq!(*log.borrow(), ["bell 1000", "bell off"]);
        assert!(s.failed());
    }

    /// QUAL 1: an error that stops the stream falls back without a reopen, and a later reopen request does not undo it.
    #[test]
    fn a_fatal_error_falls_back_at_once() {
        let log = Log::default();
        let (mut s, health) = speaker(2, &log);
        note_error(&health.borrow(), ErrorKind::BackendError);
        note_error(&health.borrow(), ErrorKind::DeviceChanged);
        s.sound(60);
        assert_eq!(*log.borrow(), ["bell 60"]);
    }
}
