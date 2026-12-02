//! The golden harness (docs/test-strategy.md § 2.4-2.5, § 3): the recorded runs and the replay fake.
pub mod play;
pub mod replay;
pub mod run;

/// The shipped `original/COMCASE.CMR` (read only), as the composition root finds it: the stand runs the original with it.
pub fn shipped_music() -> Option<app::sound::Music> {
    app::sound::Music::from_bytes(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../original/COMCASE.CMR")).ok()?)
}
