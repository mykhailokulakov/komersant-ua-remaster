//! Raw mode, the alternate screen and the hidden cursor, put back on every way out: the guard's `Drop` (a normal end, Esc and
//! `1`, a bankruptcy's game over, an error returned), the panic hook, and SIGINT, SIGTERM, SIGHUP and SIGQUIT.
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

/// Restores the terminal when dropped.
pub struct Guard(());

/// The terminal's size in columns and rows.
pub fn size() -> std::io::Result<(u16, u16)> {
    crossterm::terminal::size()
}

/// Raw mode, the alternate screen and a hidden cursor, the restore armed, and the signals watched.
pub fn enter() -> std::io::Result<Guard> {
    crossterm::terminal::enable_raw_mode()?;
    let guard = Guard::arm(Box::new(std::io::stdout()), true);
    crossterm::execute!(std::io::stdout(), crossterm::terminal::EnterAlternateScreen, crossterm::cursor::Hide)?;
    watch_signals()?;
    Ok(guard)
}

impl Guard {
    /// Arms the restore, writing to `out`; `raw` says whether raw mode was turned on and must be turned off.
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

/// Puts the terminal back, once: raw mode off, colours reset, cursor shown, main screen back.
pub fn restore() {
    let taken = RESTORE.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(mut r) = taken {
        if r.raw {
            let _ = disable_raw_mode();
        }
        let _ = crossterm::execute!(r.out, ResetColor, Show, LeaveAlternateScreen);
    }
}

/// On SIGINT, SIGTERM, SIGHUP or SIGQUIT: restore, then exit with 128 + the signal, as a shell reports it.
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
