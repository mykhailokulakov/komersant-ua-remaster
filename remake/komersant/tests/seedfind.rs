#[path = "../examples/seedfind.rs"]
#[allow(dead_code)]
mod seedfind;

use app::ports::Key;
use seedfind::support::run::{key, Run};
use seedfind::{find, key_name, run_in_lines, DEFAULT_ANSWERS};

const ST6_SEED: u32 = 0x1234_5678;
const E11: &str = "str_05d0_0e5b";

fn answers() -> Vec<(String, Key)> {
    DEFAULT_ANSWERS.iter().map(|(id, k)| (id.to_string(), key(k).unwrap())).collect()
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn seed_12345678h_predicts_st6s_first_arm_on_its_day() {
    let hit = find(E11, 31, [ST6_SEED], &answers()).expect("E11 within 31 days");
    assert_eq!((hit.seed, hit.date, hit.keys.len()), (ST6_SEED, (20, 1, 2000), 109));
    let st6 = Run::load("events-year-78563412").unwrap();
    assert_eq!(st6.seed, ST6_SEED);
    assert_eq!(hit.keys, st6.keys[..109], "the finder's keys are not ST6's first 109");
}

#[test]
fn the_stated_days_include_the_last_one() {
    assert_eq!(find(E11, 20, [ST6_SEED], &answers()).map(|h| h.date), Some((20, 1, 2000)));
    assert_eq!(find(E11, 19, [ST6_SEED], &answers()), None);
}

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_answers_reach_st6s_paid_ransom_and_an_override_refuses_it() {
    let hit = find("str_05d0_199e", 200, [ST6_SEED], &answers()).expect("the paid ransom within 200 days");
    assert_eq!((hit.date, hit.keys.len()), ((18, 6, 2000), 928));
    assert_eq!(hit.keys, Run::load("events-year-78563412").unwrap().keys[..928]);
    let mut refuse = answers();
    refuse.push(("str_05d0_1948".into(), Key::Char(' ')));
    assert_eq!(find("str_05d0_199e", 200, [ST6_SEED], &refuse), None);
}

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

#[test]
#[cfg_attr(no_verify, ignore = "private file (KOMERSANT_NO_VERIFY)")]
fn the_printed_lines_are_st6s_run_in_lines() {
    let hit = find(E11, 31, [ST6_SEED], &answers()).unwrap();
    let run_in = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/stand/runs/events-year-78563412/run.in")).expect("spec/stand/runs/events-year-78563412/run.in");
    let st6_keys: Vec<&str> = run_in.lines().find_map(|l| l.strip_prefix("keys ")).unwrap().split(' ').take(109).collect();
    let expected = format!("seed 78563412  # LongInt 12345678; {E11} on 20-1-2000 after 109 keys\nkeys {}\n", st6_keys.join(" "));
    assert_eq!(run_in_lines(&hit, E11), expected);
}

#[test]
fn key_names_read_back_through_the_run_in_parser() {
    for name in ["enter", "esc", "bs", "home", "space", "a", "z", "0", "9", "f1", "f10"] {
        assert_eq!(key_name(key(name).unwrap()), name);
    }
}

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
