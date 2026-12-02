//! The terminal is put back on every way out: an error returned past the guard, a panic unwinding past it, and the panic hook
//! when nothing unwinds. One test, because the restore is process-wide.
use adapter_terminal::guard::{restore, Guard};
use std::io::Write;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);
impl Write for Shared {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Shared {
    /// Takes what was written; true when it holds crossterm's show-cursor and leave-alternate-screen.
    fn restored(&self) -> bool {
        let b = String::from_utf8(std::mem::take(&mut *self.0.lock().unwrap())).unwrap();
        b.contains("\u{1b}[?25h") && b.contains("\u{1b}[?1049l")
    }
}

fn fails(out: &Shared) -> Result<(), String> {
    let _guard = Guard::arm(Box::new(out.clone()), false);
    Err::<(), String>("a run-time error".into())?;
    Ok(())
}

#[test]
fn the_terminal_is_restored_on_an_error_a_panic_and_from_the_hook_once() {
    let out = Shared::default();
    assert!(fails(&out).is_err());
    assert!(out.restored(), "error path");

    let unwound = std::panic::catch_unwind(|| {
        let _guard = Guard::arm(Box::new(out.clone()), false);
        panic!("a fault in the game");
    });
    assert!(unwound.is_err());
    assert!(out.restored(), "panic, unwinding");

    let o = out.clone();
    let hooked = std::thread::spawn(move || {
        std::mem::forget(Guard::arm(Box::new(o), false)); // no Drop: only the hook can restore
        panic!("a fault with no unwinding guard");
    })
    .join();
    assert!(hooked.is_err());
    assert!(out.restored(), "panic hook");

    restore();
    assert!(!out.restored(), "a second restore writes nothing");
}
