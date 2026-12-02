//! `Presenter` and `PlayerInput` on a terminal (docs/architecture.md § 6): the 80 × 25 screen, the original's geometry, the
//! key mapping, and the guard that puts the terminal back on every way out.
pub mod draw;
pub mod guard;
pub mod keys;
pub mod screen;
pub mod terminal;
pub mod text;
pub mod transition;

pub use guard::Guard;
pub use terminal::Terminal;
