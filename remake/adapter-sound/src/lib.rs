pub mod synth;

use app::ports::Speaker;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::ErrorKind;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::time::{Duration, Instant};
use synth::{push_newest, Event, Player, QUEUE};

const LATENCY: Duration = Duration::from_millis(30);

const HEALTHY: u8 = 0;
const REOPEN: u8 = 1;
const FAILED: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovery {
    Ignore,
    Reopen,
    Fallback,
}

pub fn recovery(kind: ErrorKind) -> Recovery {
    match kind {
        ErrorKind::Xrun | ErrorKind::RealtimeDenied => Recovery::Ignore,
        ErrorKind::DeviceChanged | ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated => Recovery::Reopen,
        _ => Recovery::Fallback,
    }
}

pub fn note_error(health: &AtomicU8, kind: ErrorKind) {
    match recovery(kind) {
        Recovery::Ignore => {}
        Recovery::Reopen => {
            let _ = health.compare_exchange(HEALTHY, REOPEN, Ordering::Relaxed, Ordering::Relaxed);
        }
        Recovery::Fallback => health.store(FAILED, Ordering::Relaxed),
    }
}

pub trait Output {
    fn send(&mut self, at: Instant, event: Event);
    fn describe(&self) -> String;
}

pub type Opener = Box<dyn FnMut(Arc<AtomicU8>) -> Result<Box<dyn Output>, String>>;

#[cfg(target_os = "linux")]
pub fn quiet_alsa() {
    use std::ffi::{c_char, c_int};
    type Handler = unsafe extern "C" fn(*const c_char, c_int, *const c_char, c_int, *const c_char);
    #[link(name = "asound")]
    extern "C" {
        fn snd_lib_error_set_handler(handler: Option<Handler>) -> c_int;
    }
    unsafe extern "C" fn ignore(_: *const c_char, _: c_int, _: *const c_char, _: c_int, _: *const c_char) {}
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        snd_lib_error_set_handler(Some(ignore));
    });
}

#[cfg(not(target_os = "linux"))]
pub fn quiet_alsa() {}

pub const STREAM_STOPPED: &str = "the audio stream stopped";

pub struct PcSpeaker {
    output: Option<Box<dyn Output>>,
    health: Arc<AtomicU8>,
    open: Opener,
    fallback: Box<dyn Speaker>,
    reopen_failed: Option<String>,
    on: bool,
}

impl PcSpeaker {
    pub fn open(fallback: Box<dyn Speaker>) -> Result<PcSpeaker, String> {
        quiet_alsa();
        Self::with_opener(Box::new(|health| CpalOutput::open(health).map(|o| Box::new(o) as Box<dyn Output>)), fallback)
    }

    pub fn with_opener(mut open: Opener, fallback: Box<dyn Speaker>) -> Result<PcSpeaker, String> {
        let health = Arc::new(AtomicU8::new(HEALTHY));
        let output = open(health.clone())?;
        Ok(PcSpeaker { output: Some(output), health, open, fallback, reopen_failed: None, on: true })
    }

    pub fn failed(&self) -> bool {
        self.health.load(Ordering::Relaxed) == FAILED
    }

    pub fn trouble(&self) -> Option<String> {
        self.failed().then(|| self.reopen_failed.clone().unwrap_or_else(|| STREAM_STOPPED.into()))
    }

    pub fn describe(&self) -> String {
        self.output.as_ref().map_or_else(|| "no output".into(), |o| o.describe())
    }

    fn reopen(&mut self) {
        self.output = None;
        self.health = Arc::new(AtomicU8::new(HEALTHY));
        match (self.open)(self.health.clone()) {
            Ok(output) => self.output = Some(output),
            Err(why) => {
                self.reopen_failed = Some(why);
                self.health.store(FAILED, Ordering::Relaxed);
            }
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
        if self.on {
            self.send(Event::Sound(hz));
        }
    }
    fn no_sound(&mut self) {
        self.send(Event::NoSound);
    }
    fn beep(&mut self) {
        if self.on {
            self.fallback.beep();
        }
    }
    fn set_on(&mut self, on: bool) {
        self.on = on;
    }
}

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
        let events = Arc::new(Mutex::new(VecDeque::with_capacity(QUEUE)));
        let received = events.clone();
        let callbacks = Arc::new(AtomicU64::new(0));
        let mut player = Player::new(sample_rate, LATENCY);
        let counted = callbacks.clone();
        let data = move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let now = Instant::now();
            player.at_least(2 * (out.len() / usize::from(channels)) as u64);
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
        fn beep(&mut self) {
            self.0.borrow_mut().push("bell beep".into());
        }
        fn set_on(&mut self, on: bool) {
            panic!("PcSpeaker keeps the switch itself; its fallback is never told ({on})")
        }
    }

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
        assert_eq!(s.trouble(), None, "a reopen that worked is no trouble");
    }

    #[test]
    fn a_failed_reopen_falls_back_to_the_bell() {
        let log = Log::default();
        let (mut s, health) = speaker(1, &log);
        note_error(&health.borrow(), ErrorKind::DeviceNotAvailable);
        s.sound(1000);
        s.no_sound();
        assert_eq!(*log.borrow(), ["bell 1000", "bell off"]);
        assert!(s.failed());
        assert_eq!(s.trouble().as_deref(), Some("gone"), "the reopen's own reason");
    }

    #[test]
    fn a_fatal_error_falls_back_at_once() {
        let log = Log::default();
        let (mut s, health) = speaker(2, &log);
        note_error(&health.borrow(), ErrorKind::BackendError);
        note_error(&health.borrow(), ErrorKind::DeviceChanged);
        s.sound(60);
        assert_eq!(*log.borrow(), ["bell 60"]);
        assert_eq!(s.trouble().as_deref(), Some(STREAM_STOPPED), "a stopped stream is trouble");
    }

    #[test]
    fn the_sound_off_sends_no_tone_and_no_beep() {
        let log = Log::default();
        let (mut s, _) = speaker(1, &log);
        s.beep();
        s.set_on(false);
        s.sound(1000);
        s.beep();
        s.no_sound();
        s.set_on(true);
        s.sound(2000);
        s.beep();
        assert_eq!(*log.borrow(), ["bell beep", "output 1 NoSound", "output 1 Sound(2000)", "bell beep"]);
    }

    #[test]
    fn the_sound_off_rings_no_fallback_bell() {
        let log = Log::default();
        let (mut s, health) = speaker(1, &log);
        note_error(&health.borrow(), ErrorKind::BackendError);
        s.set_on(false);
        s.sound(60);
        s.beep();
        assert_eq!(*log.borrow(), Vec::<String>::new());
    }
}
