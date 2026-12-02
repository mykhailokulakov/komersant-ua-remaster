//! SF1 (KOM-181): the seed finder of `examples/seedfind.rs` predicts what the year recording ST6 (KOM-179) shows.
#[path = "../examples/seedfind.rs"]
#[allow(dead_code)]
mod seedfind;

use app::ports::Key;
use seedfind::support::run::{key, Run};
use seedfind::{find, key_name, run_in_lines, DEFAULT_ANSWERS};

/// ST6's seed: `run.in`'s `seed 78563412`, the bytes in memory order, is the LongInt 12345678h.
const ST6_SEED: u32 = 0x1234_5678;
/// E11's first box, «Инюрколлегия», the first arm ST6 recorded (`meta.txt`; `expect.tsv` row 109, 20-Jan-2000).
const E11: &str = "str_05d0_0e5b";

fn answers() -> Vec<(String, Key)> {
    DEFAULT_ANSWERS.iter().map(|(id, k)| (id.to_string(), key(k).unwrap())).collect()
}

#[test]
fn seed_12345678h_predicts_st6s_first_arm_on_its_day() {
    let hit = find(E11, 31, [ST6_SEED], &answers()).expect("E11 within 31 days");
    assert_eq!((hit.seed, hit.date, hit.keys.len()), (ST6_SEED, (20, 1, 2000), 109));
    let st6 = Run::load("events-year-78563412").unwrap();
    assert_eq!(st6.seed, ST6_SEED);
    assert_eq!(hit.keys, st6.keys[..109], "the finder's keys are not ST6's first 109");
}

/// DAYS counts 1-Jan-2000 as day 1 and includes its last day: E11 on 20-Jan-2000 is found within 20 days and not within 19.
#[test]
fn the_stated_days_include_the_last_one() {
    assert_eq!(find(E11, 20, [ST6_SEED], &answers()).map(|h| h.date), Some((20, 1, 2000)));
    assert_eq!(find(E11, 19, [ST6_SEED], &answers()), None);
}

/// The answers: ST6 paid the ransom with `1` at key 928, and «Молодец!» (`str_05d0_199e`) shows after it on 18-Jun-2000 (`expect.tsv`
/// row 928). With the ransom's answer overridden to `space` (refused), it never shows.
#[test]
fn the_answers_reach_st6s_paid_ransom_and_an_override_refuses_it() {
    let hit = find("str_05d0_199e", 200, [ST6_SEED], &answers()).expect("the paid ransom within 200 days");
    assert_eq!((hit.date, hit.keys.len()), ((18, 6, 2000), 928));
    assert_eq!(hit.keys, Run::load("events-year-78563412").unwrap().keys[..928]);
    let mut refuse = answers();
    refuse.push(("str_05d0_1948".into(), Key::Char(' ')));
    assert_eq!(find("str_05d0_199e", 200, [ST6_SEED], &refuse), None);
}

/// A seed that draws the 5% joke box (`str_0ab6_1b33`, `spec/intro-credits.md` rule 9) before the welcome box gets one `enter` more
/// for it, so that `1` still answers the player count. 12345680h is such a seed; its racetrack is the finder's own prediction, not
/// a recording.
#[test]
fn a_seed_with_the_joke_box_gets_one_more_enter() {
    let hit = find("racetrack", 31, [0x1234_5680], &answers()).expect("the racetrack within 31 days");
    let start: Vec<Key> = ["enter", "2", "enter", "enter", "1", "enter", "a", "enter"].iter().map(|k| key(k).unwrap()).collect();
    assert_eq!(hit.keys[..8], start);
    assert_eq!(
        (hit.date, hit.keys.len()),
        ((23, 1, 2000), 130),
        "the finder's own prediction, unconfirmed by any stand run: a change detector, to be replaced by the stand's value if a recording covers seed 12345680h"
    );
}

/// The printed lines for ST6's E11 hit: the `seed` line in `run.in`'s byte order, and the `keys` line word for word as the first
/// 109 keys of ST6's own `run.in`.
#[test]
fn the_printed_lines_are_st6s_run_in_lines() {
    let hit = find(E11, 31, [ST6_SEED], &answers()).unwrap();
    let run_in = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/stand/runs/events-year-78563412/run.in")).unwrap();
    let st6_keys: Vec<&str> = run_in.lines().find_map(|l| l.strip_prefix("keys ")).unwrap().split(' ').take(109).collect();
    let expected = format!("seed 78563412  # LongInt 12345678; {E11} on 20-1-2000 after 109 keys\nkeys {}\n", st6_keys.join(" "));
    assert_eq!(run_in_lines(&hit, E11), expected);
}

/// Every key name the finder can print reads back as the same key through `run.in`'s parser.
#[test]
fn key_names_read_back_through_the_run_in_parser() {
    for name in ["enter", "esc", "bs", "home", "space", "a", "z", "0", "9", "f1", "f10"] {
        assert_eq!(key_name(key(name).unwrap()), name);
    }
}

/// The three defaults ST6 never reached, each typed at the read after its view: `0` at the racetrack of seed 12345680h (on
/// 23-Jan-2000, after 130 keys), Esc at the casino menu of seed 1234567Dh (13-Feb-2000, after 244 keys) and `1` at «Крупье», the
/// leaving question after it. The target is the first land bill (`str_0000_01f4`), which comes after both visits. The key counts
/// are the finder's own predictions, unconfirmed by any stand run.
#[test]
fn the_racetrack_and_casino_defaults_are_typed_where_their_views_ask() {
    let race = find("str_0000_01f4", 366, [0x1234_5680], &answers()).expect("the land bill within a year");
    assert_eq!(race.keys[130], Key::Char('0'));
    let casino = find("str_0000_01f4", 366, [0x1234_567D], &answers()).expect("the land bill within a year");
    assert_eq!(casino.keys[244..246], [Key::Esc, Key::Char('1')]);
    for hit in [&race, &casino] {
        let answered = hit.keys[8..].iter().filter(|k| **k != Key::Char(' ')).count();
        assert_eq!(answered, if hit.seed == 0x1234_5680 { 1 } else { 2 }, "seed {:08x}: an answer where no view asked", hit.seed);
    }
}
