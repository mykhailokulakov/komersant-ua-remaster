use crossterm::cursor::Show;
use crossterm::style::ResetColor;
use crossterm::terminal::{disable_raw_mode, LeaveAlternateScreen};
use std::io::Write;
use std::sync::{Mutex, Once};

struct Restore {
    out: Box<dyn Write + Send>,
    raw: bool,
}

static RESTORE: Mutex<Option<Restore>> = Mutex::new(None);
static HOOK: Once = Once::new();

pub struct Guard(());

pub fn size() -> std::io::Result<(u16, u16)> {
    crossterm::terminal::size()
}

pub fn enter() -> std::io::Result<Guard> {
    crossterm::terminal::enable_raw_mode()?;
    let guard = Guard::arm(Box::new(std::io::stdout()), true);
    crossterm::execute!(std::io::stdout(), crossterm::terminal::EnterAlternateScreen, crossterm::cursor::Hide)?;
    watch_signals()?;
    Ok(guard)
}

impl Guard {
    pub fn arm(out: Box<dyn Write + Send>, raw: bool) -> Guard {
        *RESTORE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Restore { out, raw });
        HOOK.call_once(|| {
            let default = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                restore();
                default(info);
            }));
        });
        Guard(())
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        restore();
    }
}

pub fn restore() {
    let taken = RESTORE.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(mut r) = taken {
        if r.raw {
            let _ = disable_raw_mode();
        }
        let _ = crossterm::execute!(r.out, ResetColor, Show, LeaveAlternateScreen);
    }
}

#[cfg(unix)]
pub fn watch_signals() -> std::io::Result<()> {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};
    let mut signals = signal_hook::iterator::Signals::new([SIGINT, SIGTERM, SIGHUP, SIGQUIT])?;
    std::thread::spawn(move || {
        if let Some(sig) = signals.forever().next() {
            restore();
            std::process::exit(128 + sig);
        }
    });
    Ok(())
}

#[cfg(windows)]
pub fn watch_signals() -> std::io::Result<()> {
    use signal_hook::consts::{SIGBREAK, SIGINT};
    for sig in [SIGINT, SIGBREAK] {
        #[allow(unsafe_code)]
        unsafe {
            signal_hook::low_level::register(sig, move || {
                restore();
                std::process::exit(128 + sig);
            })?;
        }
    }
    Ok(())
}
