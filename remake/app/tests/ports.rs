mod support;
use app::ports::*;
use domain::high_scores::{ScoreRow, ScoreTable};
use support::*;

fn t0() -> Timestamp {
    Timestamp { year: 1991, month: 9, day: 27, hour: 12, minute: 0, second: 0, hundredths: 74 }
}

#[test]
fn clock_sleep_is_recorded_and_does_not_move_now() {
    let mut c = FakeClock::new(t0());
    c.sleep(500);
    assert_eq!(c.now(), t0());
    assert_eq!(c.slept, vec![500]);
}

#[test]
fn input_hands_out_keys_then_fails_when_they_run_out() {
    let mut i = FakeInput::new(vec![Entry::Key(Key::Enter), Entry::Key(Key::Char('2'))]);
    assert_eq!(i.next_key(20), Some(Key::Enter));
    assert_eq!(i.next_key(20), Some(Key::Char('2')));
    i.assert_done();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || i.next_key(20)));
    let msg = *r.unwrap_err().downcast::<String>().unwrap();
    assert!(msg.contains("after 2 entries"), "{msg}");
}

#[test]
#[should_panic(expected = "1 entries unused")]
fn input_fails_on_unused_keys() {
    FakeInput::new(vec![Entry::Key(Key::Home)]).assert_done();
}

#[test]
fn input_line_entry_is_raw_text() {
    let mut i = FakeInput::new(vec![Entry::Line(" 12a".into())]);
    assert_eq!(i.read_line(10), " 12a");
}

#[test]
fn presenter_records_views() {
    let mut p = FakePresenter::default();
    let v = View::Text(Line::with("str_0000_0009", vec![Param::Int(5)]));
    p.show(v.clone());
    assert_eq!(p.views, vec![v]);
}

#[test]
fn speaker_records_every_call() {
    let mut s = FakeSpeaker::default();
    s.sound(1000);
    s.no_sound();
    s.beep();
    s.set_on(false);
    assert_eq!(s.tones(), [Tone::Sound(1000), Tone::NoSound, Tone::Beep, Tone::On(false)]);
}

#[test]
fn messages_return_id_and_params() {
    let t = FakeMessages::new(&["str_0000_0000"]).text(MessageId("str_0000_0000"), &[Param::Int(1), Param::Text("x".into())]);
    assert_eq!(t.as_deref(), Ok("str_0000_0000:1,x"));
}

#[test]
fn messages_show_a_money_param_by_its_number() {
    let m = domain::money::format_money(domain::real48::Real48::from_i32(-5), true).unwrap();
    let t = FakeMessages::new(&["str_0db6_45db"]).text(MessageId("str_0db6_45db"), &[Param::Money(m)]);
    assert_eq!(t.as_deref(), Ok("str_0db6_45db:money(-     5)"));
}

#[test]
fn messages_reject_an_unknown_id() {
    let m = FakeMessages::new(&["str_0db6_45db"]);
    let money = domain::money::format_money(domain::real48::Real48::from_i32(5), true).unwrap();
    let unknown = MessageId("test_unknown_row");
    for params in [vec![], vec![Param::Money(money)]] {
        assert_eq!(m.text(unknown, &params), Err(MessageError::UnknownId(unknown)));
    }
}

#[test]
fn input_flush_drops_only_pending_keys() {
    let mut i = FakeInput::new(vec![Entry::Pending(Key::Enter), Entry::Pending(Key::Char('x')), Entry::Key(Key::Char('1'))]);
    i.flush();
    assert_eq!((i.consumed, i.flushes), (2, 1), "each dropped key is still read");
    i.flush();
    assert_eq!(i.next_key(u32::MAX), Some(Key::Char('1')), "a flush with nothing pending drops nothing");
    i.assert_done();
}

#[test]
fn input_reads_a_pending_key_without_a_flush() {
    let mut i = FakeInput::new(vec![Entry::Pending(Key::Home)]);
    assert_eq!(i.next_key(u32::MAX), Some(Key::Home));
    i.assert_done();
}

#[test]
#[should_panic(expected = "F11 is not a key the original reads")]
fn input_rejects_a_pending_key_the_original_cannot_read() {
    FakeInput::new(vec![Entry::Pending(Key::F(11))]).next_key(20);
}

#[test]
fn input_rejects_an_other_byte_the_adapter_never_gives() {
    let ranges = [
        (0x01, 0x02), (0x04, 0x07), (0x0A, 0x0C), (0x0E, 0x1A), (0x1C, 0x1F), (0x7F, 0x7F), (0x83, 0x83), (0x8F, 0x99),
        (0x9E, 0xA6), (0xAC, 0xB2), (0xC8, 0xC9), (0xCB, 0xCB), (0xCD, 0xCD), (0xCF, 0xD2), (0xD4, 0xF1), (0xF3, 0xFF),
    ];
    for b in 0..=255u8 {
        let given = ranges.iter().any(|&(lo, hi)| (lo..=hi).contains(&b));
        let r = std::panic::catch_unwind(|| FakeInput::new(vec![Entry::Key(Key::Other(b))]).next_key(20));
        match r {
            Ok(k) => assert!(given && k == Some(Key::Other(b)), "{b:#04X} accepted"),
            Err(e) => {
                let msg = *e.downcast::<String>().unwrap();
                assert!(!given && msg.contains("is not a byte the terminal adapter gives"), "{b:#04X}: {msg}");
            }
        }
    }
}

#[test]
#[should_panic(expected = "outside the line rule")]
fn input_rejects_a_line_with_a_character_the_editor_drops() {
    FakeInput::new(vec![Entry::Line("1\u{FF11}".into())]).read_line(10);
}

#[test]
#[should_panic(expected = "a key was scripted, read_line was called")]
fn input_rejects_a_line_read_of_a_pending_key() {
    FakeInput::new(vec![Entry::Pending(Key::Enter)]).read_line(10);
}

#[test]
#[should_panic(expected = "F11 is not a key the original reads")]
fn input_rejects_a_key_the_original_cannot_read() {
    FakeInput::new(vec![Entry::Key(Key::F(11))]).next_key(20);
}

#[test]
fn input_rejects_a_control_code_char() {
    for c in ['\t', '\u{1}', '\r', '\u{1b}', '\u{8}', '\0', '\u{7f}'] {
        let r = std::panic::catch_unwind(|| FakeInput::new(vec![Entry::Key(Key::Char(c))]).next_key(20));
        let msg = *r.unwrap_err().downcast::<String>().unwrap();
        assert!(msg.contains("is a control code"), "{c:?}: {msg}");
    }
    assert_eq!(FakeInput::new(vec![Entry::Key(Key::Char('a'))]).next_key(20), Some(Key::Char('a')));
}

#[test]
fn input_rejects_a_control_code_in_a_line() {
    for line in ["1\t", "\u{1b}", "12\r", "\u{7f}"] {
        let r = std::panic::catch_unwind(|| FakeInput::new(vec![Entry::Line(line.into())]).read_line(126));
        let msg = *r.unwrap_err().downcast::<String>().unwrap();
        assert!(msg.contains("holds a control code"), "{line:?}: {msg}");
    }
    assert_eq!(FakeInput::new(vec![Entry::Line("1 000.5".into())]).read_line(126), "1 000.5");
}

#[test]
#[should_panic(expected = "is longer than max = 16")]
fn input_rejects_a_line_longer_than_max() {
    FakeInput::new(vec![Entry::Line("x".repeat(17))]).read_line(16);
}

fn scores_with(row: ScoreRow) -> FakeScores {
    let mut table = ScoreTable::empty();
    table.rows[0] = row;
    FakeScores::new(vec![(0, Ok(table))])
}

#[test]
fn scores_load_each_scripted_result() {
    let mut table = ScoreTable::empty();
    table.rows[0].name = "roma".into();
    let scores = FakeScores::new(vec![
        (0, Ok(table.clone())),
        (1, Err(ScoreProblem::BadSize(659))),
        (2, Err(ScoreProblem::BadText { row: 14, field: "date", len: 9 })),
        (3, Err(ScoreProblem::NotAFile)),
        (4, Err(ScoreProblem::Unreadable)),
        (5, Err(ScoreProblem::BadFormat { line: 17 })),
    ]);
    assert_eq!(scores.load(0), Ok(table));
    assert_eq!(scores.load(1), Err(ScoreProblem::BadSize(659)));
    assert_eq!(scores.load(2), Err(ScoreProblem::BadText { row: 14, field: "date", len: 9 }));
    assert_eq!(scores.load(3), Err(ScoreProblem::NotAFile));
    assert_eq!(scores.load(4), Err(ScoreProblem::Unreadable));
    assert_eq!(scores.load(5), Err(ScoreProblem::BadFormat { line: 17 }));
    scores.assert_done();
}

#[test]
#[should_panic(expected = "is longer than 10")]
fn scores_reject_a_name_over_10_characters() {
    scores_with(ScoreRow { name: "x".repeat(11), ..ScoreTable::empty().rows[0].clone() });
}

#[test]
#[should_panic(expected = "is longer than 8")]
fn scores_reject_a_date_over_8_characters() {
    scores_with(ScoreRow { date: "1-01-1991".into(), ..ScoreTable::empty().rows[0].clone() });
}

#[test]
#[should_panic(expected = "has a control character")]
fn scores_reject_a_control_character_in_a_name() {
    scores_with(ScoreRow { name: "\x1b]0;pwned".into(), ..ScoreTable::empty().rows[0].clone() });
}

#[test]
#[should_panic(expected = "scripts a shipped row")]
fn scores_reject_a_scripted_shipped_row() {
    scores_with(ScoreRow { name: "a".into(), shipped: Some(domain::high_scores::ShippedPlayer::Roman), ..ScoreTable::empty().rows[0].clone() });
}

#[test]
fn scores_accept_a_ukrainian_name() {
    for name in ["Іван", "Ґанок", "Мар’яна"] {
        scores_with(ScoreRow { name: name.into(), ..ScoreTable::empty().rows[0].clone() }).load(0).unwrap();
    }
}

#[test]
#[should_panic(expected = "outside the score characters")]
fn scores_reject_a_wide_letter_in_a_name() {
    scores_with(ScoreRow { name: "漢".into(), ..ScoreTable::empty().rows[0].clone() });
}

#[test]
fn scores_serve_a_saved_table_on_the_next_load() {
    let scores = FakeScores::new(vec![(4, Ok(ScoreTable::empty()))]);
    let mut table = ScoreTable::empty();
    table.rows[0].name = "Іван".into();
    assert_eq!(scores.save(4, &table), Ok(()));
    assert_eq!(scores.load(4), Ok(table.clone()));
    assert_eq!(*scores.saves.borrow(), [(4, table)]);
}

#[test]
fn scores_fail_a_scripted_save() {
    let scores = FakeScores::new(vec![(4, Ok(ScoreTable::empty()))]).failing_saves(vec![SaveProblem::Unwritable]);
    assert_eq!(scores.save(4, &ScoreTable::zeroed()), Err(SaveProblem::Unwritable));
    assert_eq!(scores.load(4), Ok(ScoreTable::empty()));
    scores.assert_done();
}

#[test]
#[should_panic(expected = "has a bidi override")]
fn scores_reject_saving_a_name_the_writer_refuses() {
    let mut table = ScoreTable::empty();
    table.rows[3].name = "a\u{202e}b".into();
    let _ = FakeScores::default().save(0, &table);
}

#[test]
#[should_panic(expected = "is never given for a table the app makes")]
fn scores_reject_a_save_failure_the_adapter_never_gives() {
    let _ = FakeScores::default().failing_saves(vec![SaveProblem::BadText { row: 0, field: "name" }]);
}

#[test]
#[should_panic(expected = "save failures [Unwritable] never used")]
fn scores_reject_an_unused_save_failure() {
    FakeScores::default().failing_saves(vec![SaveProblem::Unwritable]).assert_done();
}

#[test]
#[should_panic(expected = "has no line 18")]
fn scores_reject_bad_format_past_line_17() {
    FakeScores::new(vec![(0, Err(ScoreProblem::BadFormat { line: 18 }))]);
}

#[test]
#[should_panic(expected = "has a bidi override")]
fn scores_reject_a_bidi_override_in_a_date() {
    scores_with(ScoreRow { date: "\u{202E}1-01-93".into(), ..ScoreTable::empty().rows[0].clone() });
}

#[test]
#[should_panic(expected = "table 0 scripted twice")]
fn scores_reject_a_table_number_scripted_twice() {
    FakeScores::new(vec![(0, Ok(ScoreTable::empty())), (0, Err(ScoreProblem::NotAFile))]);
}

#[test]
fn scores_accept_every_kind_of_character_rec_gives() {
    let row = ScoreRow { name: "ЄЇєї░☺⌂\u{a0}Ab".into(), ..ScoreTable::empty().rows[0].clone() };
    scores_with(row).load(0).unwrap();
}

#[test]
#[should_panic(expected = "size 660 is never refused")]
fn scores_reject_bad_size_660() {
    FakeScores::new(vec![(0, Err(ScoreProblem::BadSize(660)))]);
}

#[test]
#[should_panic(expected = "size 662 is never refused")]
fn scores_reject_bad_size_over_661() {
    FakeScores::new(vec![(0, Err(ScoreProblem::BadSize(662)))]);
}

#[test]
#[should_panic(expected = "length 10 is within its field")]
fn scores_reject_bad_text_within_the_field() {
    FakeScores::new(vec![(0, Err(ScoreProblem::BadText { row: 0, field: "name", len: 10 }))]);
}

#[test]
#[should_panic(expected = "has no row 15")]
fn scores_reject_bad_text_past_row_14() {
    FakeScores::new(vec![(0, Err(ScoreProblem::BadText { row: 15, field: "name", len: 11 }))]);
}

#[test]
#[should_panic(expected = "has no field \"time\"")]
fn scores_reject_bad_text_in_another_field() {
    FakeScores::new(vec![(0, Err(ScoreProblem::BadText { row: 0, field: "time", len: 11 }))]);
}

#[test]
#[should_panic(expected = "table 7 not scripted")]
fn scores_reject_an_unscripted_table() {
    let _ = FakeScores::default().load(7);
}

#[test]
#[should_panic(expected = "tables [0] never loaded")]
fn scores_reject_an_unused_entry() {
    FakeScores::new(vec![(0, Ok(ScoreTable::empty()))]).assert_done();
}

#[test]
fn input_can_script_a_timeout() {
    let mut i = FakeInput::new(vec![Entry::Timeout, Entry::Key(Key::Del)]);
    assert_eq!(i.next_key(20), None);
    assert_eq!(i.next_key(20), Some(Key::Del));
}

#[test]
fn second_of_day_counts_from_midnight() {
    let t = Timestamp { hour: 1, minute: 2, second: 3, ..t0() };
    assert_eq!(t.second_of_day(), 3723);
}

#[test]
fn elapsed_seconds_do_not_depend_on_the_zone_offset() {
    let elapsed = |a: Timestamp, b: Timestamp| {
        let d = b.second_of_day() as i64 - a.second_of_day() as i64;
        if d < 0 { d + 86400 } else { d }
    };
    let (a, b) = (t0(), Timestamp { hour: 12, minute: 5, second: 30, ..t0() });
    for zone in [0u8, 2, 9, 23] {
        let shift = |t: Timestamp| Timestamp { hour: (t.hour + zone) % 24, ..t };
        assert_eq!(elapsed(shift(a), shift(b)), 330);
    }
    let (late, early) = (Timestamp { hour: 23, minute: 59, second: 0, ..t0() }, Timestamp { hour: 0, minute: 1, second: 0, ..t0() });
    assert_eq!(elapsed(late, early), 120);
}

fn at(second: u8) -> Timestamp {
    Timestamp { second, hundredths: 0, ..t0() }
}

fn date(year: u16, month: u8, day: u8) -> Timestamp {
    Timestamp { year, month, day, ..t0() }
}

fn rejected(t: Timestamp) -> String {
    let r = std::panic::catch_unwind(|| {
        ScriptedClock::new(t);
    });
    *r.err().unwrap_or_else(|| panic!("{t:?} accepted")).downcast::<String>().unwrap()
}

#[test]
fn scripted_clock_moves_only_by_waits() {
    let mut c = ScriptedClock::new(at(1));
    assert_eq!(c.now(), at(1));
    c.sleep(2000);
    assert_eq!(c.now(), at(3));
    let mut i = FakeInput::timed(vec![Entry::Timeout, Entry::KeyAfter(130, Key::Enter)], &c);
    assert_eq!(i.next_key(20), None);
    assert_eq!(i.next_key(500), Some(Key::Enter));
    assert_eq!((c.now(), i.waits.clone()), (Timestamp { hundredths: 15, ..at(3) }, vec![20, 500]));
}

#[test]
fn scripted_clock_accepts_real_dates() {
    for t in [date(2000, 2, 29), date(2004, 2, 29), date(1970, 1, 1), date(2026, 4, 30), date(2026, 12, 31)] {
        ScriptedClock::new(t).now();
    }
}

#[test]
fn scripted_clock_rejects_31_february() {
    assert!(rejected(date(2000, 2, 31)).contains("day 31 of 2000-2"));
}

#[test]
fn scripted_clock_rejects_29_february_of_a_common_year() {
    assert!(rejected(date(2001, 2, 29)).contains("out of range"));
    assert!(rejected(date(2100, 2, 29)).contains("out of range"));
}

#[test]
fn scripted_clock_rejects_31_april() {
    for m in [4, 6, 9, 11] {
        assert!(rejected(date(2026, m, 31)).contains("out of range"), "month {m}");
    }
}

#[test]
fn scripted_clock_rejects_day_0() {
    assert!(rejected(date(2026, 1, 0)).contains("day 0"));
}

#[test]
fn scripted_clock_rejects_month_0_and_13() {
    assert!(rejected(date(2026, 0, 1)).contains("month 0"));
    assert!(rejected(date(2026, 13, 1)).contains("month 13"));
}

#[test]
fn scripted_clock_rejects_year_0_and_1969() {
    assert!(rejected(date(0, 1, 1)).contains("year 0"));
    assert!(rejected(date(1969, 12, 31)).contains("year 1969"));
}

#[test]
fn scripted_clock_rejects_time_fields_out_of_range() {
    let bad = [
        Timestamp { hour: 24, ..t0() },
        Timestamp { minute: 60, ..t0() },
        Timestamp { second: 60, ..t0() },
        Timestamp { hundredths: 100, ..t0() },
    ];
    for t in bad {
        assert!(rejected(t).contains("time out of range"), "{t:?}");
    }
}

#[test]
#[should_panic(expected = "does not time out")]
fn input_rejects_a_timeout_of_an_unlimited_wait() {
    FakeInput::new(vec![Entry::Timeout]).next_key(u32::MAX);
}

#[test]
#[should_panic(expected = "cannot come within a wait of 20 ms")]
fn input_rejects_a_key_after_the_wait() {
    let c = ScriptedClock::new(at(1));
    FakeInput::timed(vec![Entry::KeyAfter(21, Key::Enter)], &c).next_key(20);
}

#[test]
#[should_panic(expected = "KeyAfter needs a timed input")]
fn input_rejects_key_after_without_a_clock() {
    FakeInput::new(vec![Entry::KeyAfter(5, Key::Enter)]).next_key(20);
}

#[test]
fn command_key_reads_digits_as_f_keys_and_backspace_as_del() {
    for n in 1..=9u8 {
        assert_eq!(command_key(Key::Char(char::from(b'0' + n))), Key::F(n));
    }
    assert_eq!(command_key(Key::Char('0')), Key::F(10));
    assert_eq!(command_key(Key::Backspace), Key::Del);
    for k in [Key::F(1), Key::Home, Key::Del, Key::Esc, Key::Enter, Key::Char('A'), Key::Char('x'), Key::Char('٣')] {
        assert_eq!(command_key(k), k, "{k:?}");
    }
}
