#[path = "../tests/support/mod.rs"]
#[allow(dead_code)]
pub mod support;

use app::ports::{Key, View};
use support::replay::is_ran_out;

pub const PREFIX: [&str; 7] = ["enter", "2", "enter", "1", "enter", "a", "enter"];
const JOKE: &str = "str_0ab6_1b33";
pub const DEFAULT_ANSWERS: [(&str, &str); 4] = [("racetrack", "0"), ("casino", "esc"), ("str_0db6_348c", "1"), ("str_05d0_1948", "1")];

#[derive(Debug, PartialEq)]
pub struct Hit {
    pub seed: u32,
    pub date: (u16, u16, u16),
    pub keys: Vec<Key>,
}

pub fn find(target: &str, days: usize, seeds: impl IntoIterator<Item = u32>, answers: &[(String, Key)]) -> Option<Hit> {
    seeds.into_iter().find_map(|seed| try_seed(seed, target, days, answers))
}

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
            return None;
        }
        assert!(day > 0, "seed {seed:08x}: no main screen after {} keys", keys.len());
        assert!(day > last_day, "seed {seed:08x}: day {day} again after {} keys, a view whose answer moves nothing", keys.len());
        last_day = day;
        keys.resize(keys.len() * 2, Key::Char(' '));
    }
}

fn shows(v: &View, name: &str) -> bool {
    match name {
        "racetrack" => matches!(v, View::Racetrack { .. }),
        "casino" => matches!(v, View::Casino),
        id => v.ids().iter().any(|m| m.0 == id),
    }
}

pub fn run_in_lines(hit: &Hit, target: &str) -> String {
    let bytes: String = hit.seed.to_le_bytes().iter().map(|b| format!("{b:02x}")).collect();
    let (d, m, y) = hit.date;
    let keys: Vec<String> = hit.keys.iter().map(|k| key_name(*k)).collect();
    format!("seed {bytes}  # LongInt {:08x}; {target} on {d}-{m}-{y} after {} keys\nkeys {}\n", hit.seed, hit.keys.len(), keys.join(" "))
}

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
