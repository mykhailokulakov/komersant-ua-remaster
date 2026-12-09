pub mod play;
pub mod replay;
pub mod run;

pub fn shipped_music() -> Option<app::sound::Music> {
    app::sound::Music::from_bytes(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/rada-1991/COMCASE.CMR")).ok()?)
}
pub mod screens;
