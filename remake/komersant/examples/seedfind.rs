//! Seed finder (SF1, KOM-181; DR-3 § 3.4): plays the game as a stand feed run does, seed after seed, until a named arm shows
//! within a stated number of days, and prints the seed and the `keys` line of a `run.in` that reaches it.
//!
//! `cargo run -q -p komersant --example seedfind -- TARGET DAYS FIRST COUNT [ID=KEY ...]`
//!
//! - TARGET: a catalogue id the arm's box shows (`str_05d0_0e5b`), or `racetrack` or `casino`.
//! - DAYS: the target must show on or before day DAYS of the game (1-Jan-2000 is day 1).
//! - FIRST, COUNT: the seeds tried, FIRST to FIRST + COUNT - 1, each the LongInt at `DS:1D08` in hex (`run.in`'s `seed 78563412`
//!   is the LongInt `12345678`).
//! - ID=KEY: the key read after a view that shows ID (or `racetrack`, `casino`), as a `run.in` key name; it replaces the default
//!   answer for ID. The defaults are ST6's (KOM-179): `0` at the racetrack, Esc at the casino menu, `1` at «Крупье» and at the
//!   ransom. Every other read gets `space`, which is "no" at every question (the yes set `{'1','Y'}`, `spec/events.md` E3).
//!
//! The model is the golden replay's (`tests/support/play.rs`, on the score files of `original/`): VCLOCK moves 37 hundredths per key read and nothing else. An arm
//! counts as shown at the key count of its first view, which is the stand's dump of that count.
#[path = "../tests/support/mod.rs"]
#[allow(dead_code)]
pub mod support;

use app::ports::{Key, View};
use support::replay::is_ran_out;

/// The keys before the first main screen, as ST5 and ST6 type them: the intro's two, the welcome box, the player count, the name
/// «a». A seed that draws the 5% joke box first (`str_0ab6_1b33`, `spec/intro-credits.md` rule 9) gets one `enter` more for it.
pub const PREFIX: [&str; 7] = ["enter", "2", "enter", "1", "enter", "a", "enter"];
const JOKE: &str = "str_0ab6_1b33";
/// ST6's answers (KOM-179): the racetrack, the casino menu, «Крупье» (its leaving question) and the ransom.
pub const DEFAULT_ANSWERS: [(&str, &str); 4] = [("racetrack", "0"), ("casino", "esc"), ("str_0db6_348c", "1"), ("str_05d0_1948", "1")];

#[derive(Debug, PartialEq)]
pub struct Hit {
    pub seed: u32,
    /// The panel's date (day, month, year) at the target, the dating rule of ST6's arms list.
    pub date: (u16, u16, u16),
    /// The keys read before the target showed; their count is the stand's dump number.
    pub keys: Vec<Key>,
}

/// The first seed of `seeds` whose `target` shows on or before day `days`, answering each read by `answers` (or `space`).
pub fn find(target: &str, days: usize, seeds: impl IntoIterator<Item = u32>, answers: &[(String, Key)]) -> Option<Hit> {
    seeds.into_iter().find_map(|seed| try_seed(seed, target, days, answers))
}

/// Plays `seed` with a script of spaces, sets each answer the views ask for and plays again from the start (ST6's method), until
/// the target shows, or day `days` passes without it.
fn try_seed(seed: u32, target: &str, days: usize, answers: &[(String, Key)]) -> Option<Hit> {
    let mut keys: Vec<Key> = PREFIX.iter().map(|k| support::run::key(k).unwrap()).collect();
    keys.resize(days * 8 + 50, Key::Char(' '));
    let (mut fixed, mut last_day) = (PREFIX.len(), 0);
    'replay: loop {
        let played = support::play::play(seed, keys.clone(), |input| input);
        let (views, ran_out) = (played.views, played.ran_out);
        if fixed == PREFIX.len() && views.iter().any(|(_, v)| shows(v, JOKE)) {
            keys.insert(3, Key::Enter);
            fixed += 1;
            continue;
        }
        let (mut day, mut date) = (0, (0, 0, 0));
        for (k, v) in &views {
            if let View::Panel(p) = v {
                if (p.day, p.month, p.year) != date {
                    (day, date) = (day + 1, (p.day, p.month, p.year));
                }
            }
            if day > days {
                return None;
            }
            if day > 0 && shows(v, target) {
                return Some(Hit { seed, date, keys: keys[..*k].to_vec() });
            }
            let Some(want) = answers.iter().rev().find(|(id, _)| shows(v, id)).map(|(_, key)| *key) else { continue };
            if *k >= fixed && *k < keys.len() && keys[*k] != want {
                keys[*k] = want;
                fixed = k + 1;
                continue 'replay;
            }
        }
        if !ran_out {
            return None; // the game ended first
        }
        assert!(day > 0, "seed {seed:08x}: no main screen after {} keys", keys.len());
        // the script ran out before day `days` passed; a longer one must reach a later day, or a read is stuck on its answer
        assert!(day > last_day, "seed {seed:08x}: day {day} again after {} keys, a view whose answer moves nothing", keys.len());
        last_day = day;
        keys.resize(keys.len() * 2, Key::Char(' '));
    }
}

/// Whether view `v` is the named one: `racetrack`, `casino`, or a view that shows the catalogue id.
fn shows(v: &View, name: &str) -> bool {
    match name {
        "racetrack" => matches!(v, View::Racetrack { .. }),
        "casino" => matches!(v, View::Casino),
        id => v.ids().iter().any(|m| m.0 == id),
    }
}

/// The `seed` and `keys` lines of a `run.in` that reaches `hit`, the seed's LongInt and the target's date and key count in a comment.
pub fn run_in_lines(hit: &Hit, target: &str) -> String {
    let bytes: String = hit.seed.to_le_bytes().iter().map(|b| format!("{b:02x}")).collect();
    let (d, m, y) = hit.date;
    let keys: Vec<String> = hit.keys.iter().map(|k| key_name(*k)).collect();
    format!("seed {bytes}  # LongInt {:08x}; {target} on {d}-{m}-{y} after {} keys\nkeys {}\n", hit.seed, hit.keys.len(), keys.join(" "))
}

/// `run.in`'s name of a key the finder types (`tests/support/run.rs` `key` reads it back).
pub fn key_name(k: Key) -> String {
    match k {
        Key::Enter => "enter".into(),
        Key::Esc => "esc".into(),
        Key::Backspace => "bs".into(),
        Key::Home => "home".into(),
        Key::Char(' ') => "space".into(),
        Key::Char(c) => c.to_string(),
        Key::F(n) => format!("f{n}"),
        k => panic!("{k:?} has no run.in name"),
    }
}

#[allow(dead_code)]
fn main() {
    // a replay ends by running out of keys (`support::replay::ran_out`), which the finder expects; any other panic is shown
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !info.payload().downcast_ref::<String>().is_some_and(|m| is_ran_out(m)) {
            hook(info)
        }
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: seedfind TARGET DAYS FIRST COUNT [ID=KEY ...]";
    let [target, days, first, count, overrides @ ..] = args.as_slice() else { panic!("{usage}") };
    let days: usize = days.parse().expect(usage);
    let first = u32::from_str_radix(first, 16).expect("FIRST is a LongInt in hex");
    let count: u32 = count.parse().expect(usage);
    let mut answers: Vec<(String, Key)> = DEFAULT_ANSWERS.iter().map(|(id, k)| (id.to_string(), support::run::key(k).unwrap())).collect();
    for o in overrides {
        let (id, k) = o.split_once('=').unwrap_or_else(|| panic!("{o}: an answer is ID=KEY"));
        answers.retain(|(i, _)| i != id);
        answers.push((id.to_string(), support::run::key(k).unwrap_or_else(|e| panic!("{e}"))));
    }
    let seeds = (0..count).map(|i| first.wrapping_add(i));
    match find(target, days, seeds, &answers) {
        Some(h) => print!("{}", run_in_lines(&h, target)),
        None => {
            eprintln!("no seed of {first:08x} to {:08x} shows {target} within {days} days", first.wrapping_add(count - 1));
            std::process::exit(1);
        }
    }
}
