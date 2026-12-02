//! E32, the phone call and the land deal (`spec/events.md` E32, faults F1 and F2): the secretary's box, the «Телефон» keypad and
//! the dial, the rings, the offer, the flight and the deal. Its draws and sums are `domain::events`; every branch that fires ends
//! the chain (05D0:4E59).
use crate::bankruptcy::{message_box, money, Ports};
use crate::daily_events::{is_yes, Stop, CITIES};
use crate::main_screen::{current, GameError, GameState};
use crate::ports::{is_line_char, wait_for_key, Key, Line, MessageId, View};
use crate::restaurant::wait_seconds;
use alloc::vec;
use core::ops::ControlFlow;
use domain::events::{briefcase, briefcase_stolen, crash, flight_back, hijack, land_deal, land_offer, phone_call, ring_count, shock, ticket};

/// `surname[1..18]` (DS:10D4, 12 bytes apart).
const SURNAMES: [MessageId; 18] = [
    MessageId("ds_10d4"),
    MessageId("ds_10e0"),
    MessageId("ds_10ec"),
    MessageId("ds_10f8"),
    MessageId("ds_1104"),
    MessageId("ds_1110"),
    MessageId("ds_111c"),
    MessageId("ds_1128"),
    MessageId("ds_1134"),
    MessageId("ds_1140"),
    MessageId("ds_114c"),
    MessageId("ds_1158"),
    MessageId("ds_1164"),
    MessageId("ds_1170"),
    MessageId("ds_117c"),
    MessageId("ds_1188"),
    MessageId("ds_1194"),
    MessageId("ds_11a0"),
];
/// `address_form[1..5]` (DS:109C, 11 bytes apart), before the surname in the secretary's text.
const ADDRESS_FORMS: [MessageId; 5] = [MessageId("ds_109c"), MessageId("ds_10a7"), MessageId("ds_10b2"), MessageId("ds_10bd"), MessageId("ds_10c8")];
/// `country_accusative[1..6]` (DS:19E4, 19 bytes apart), after «И мы теперь летим в ».
const COUNTRIES: [MessageId; 6] =
    [MessageId("ds_19e4"), MessageId("ds_19f7"), MessageId("ds_1a0a"), MessageId("ds_1a1d"), MessageId("ds_1a30"), MessageId("ds_1a43")];
const SECRETARY: &str = "str_05d0_0bd1";
const STEWARDESS: &str = "str_05d0_17ee";
/// «Билет на самолет обратно стоил ».
const RETURN_TICKET: &str = "str_05d0_1873";
/// The dial, wrong-number and ring tone.
const PHONE_HZ: u16 = 600;

fn row(id: MessageId) -> Line {
    Line::of(id, vec![])
}

/// «Доктор» / «После нервного потрясения …» (05D0:4849-4853, 05D0:4A73-4A7D).
fn doctor(p: &mut Ports) {
    message_box(p, Line::msg("str_05d0_1112"), Line::msg("str_05d0_17b6"));
}

/// E32 for the current player.
pub fn phone_call_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let Some(call) = phone_call(p.random) else {
        return Ok(ControlFlow::Continue(())); // orig: 05D0:408B
    };
    let caller = SURNAMES[usize::from(call.surname) - 1];
    let form = ADDRESS_FORMS[usize::from(call.form) - 1];
    let text = Line::msg("str_05d0_1607").then(row(form)).then(row(caller)).then(Line::msg("str_05d0_1613"));
    message_box(p, Line::msg(SECRETARY), text); // orig: 05D0:411A-415F
    p.presenter.show(View::Phone { surname: caller, number: call.number }); // orig: 05D0:4167-430F
    if g.sound_on {
        p.speaker.sound(PHONE_HZ); // the dial tone, orig: 05D0:4314-431F
    }
    if !dial(g.sound_on, &call.number, p) {
        return Ok(ControlFlow::Break(Stop::Day)); // orig: 05D0:44F3
    }
    let rings = ring_count(p.random);
    for _ in 0..rings {
        if g.sound_on {
            p.speaker.sound(PHONE_HZ); // orig: 05D0:4528-4533
        }
        wait_seconds(g, p, 1); // orig: 05D0:453B
        p.speaker.no_sound(); // orig: 05D0:4540
        wait_seconds(g, p, 2); // orig: 05D0:4548
    }
    let i = current(g);
    let Some(offer) = land_offer(rings, g.start.players[i].money, g.start.market.land_price, p.random)? else {
        message_box(p, Line::msg(SECRETARY), Line::msg("str_05d0_16af")); // orig: 05D0:4660-466A
        return Ok(ControlFlow::Break(Stop::Day));
    };
    let text = Line::with("str_05d0_16bf", vec![money(offer.acres, false)?]).then(Line::with("str_05d0_16d5", vec![money(offer.price, true)?]));
    message_box(p, row(caller), text); // orig: 05D0:4675-46D7
    let city = CITIES[usize::from(offer.city) - 1];
    let key = message_box(p, row(caller), Line::msg("str_05d0_16e5").then(row(city)).then(Line::msg("str_05d0_16f0"))); // orig: 05D0:46DA-4708
    if !is_yes(key) {
        return Ok(ControlFlow::Break(Stop::Day)); // orig: 05D0:470B-471B
    }
    let bc = g.start.players[i].rating;
    let fare = ticket(bc, &mut g.start.players[i].money, p.random)?;
    message_box(p, Line::msg(SECRETARY), Line::with("str_05d0_1717", vec![money(fare, true)?])); // orig: 05D0:4763-4797
    if g.sound_on {
        for k in 1..=100 {
            p.speaker.sound(40 * k); // orig: 05D0:479F-47CF
            p.clock.sleep(10);
        }
    }
    wait_seconds(g, p, 2); // orig: 05D0:47D4
    p.speaker.no_sound(); // orig: 05D0:47D9
    if crash(p.random) {
        message_box(p, Line::msg("str_05d0_172f"), Line::msg("str_05d0_1739")); // orig: 05D0:47F6-4800
        message_box(p, Line::msg("str_05d0_176b"), Line::msg("str_05d0_1779")); // orig: 05D0:4808-4812
        wait_seconds(g, p, 1); // orig: 05D0:481D
        message_box(p, Line::msg("str_05d0_1790"), Line::msg("str_05d0_179e")); // orig: 05D0:4822-482C
        if let Some(days) = shock(5, p.random) {
            doctor(p);
            g.calendar.hospital_days_left[i] = days; // orig: 05D0:4871
        }
    }
    if let Some(country) = hijack(p.random) {
        message_box(p, Line::msg(STEWARDESS), Line::msg("str_05d0_17f9")); // orig: 05D0:488D-4897
        message_box(p, Line::msg(STEWARDESS), Line::msg("str_05d0_1830").then(row(COUNTRIES[usize::from(country) - 1]))); // orig: 05D0:489F-48D0
        let back = flight_back(bc, &mut g.start.players[i].money, p.random)?;
        message_box(p, row(caller), Line::msg("str_05d0_1845")); // orig: 05D0:491D-4927
        message_box(p, Line::msg(SECRETARY), Line::with(RETURN_TICKET, vec![money(back, true)?])); // orig: 05D0:492F-4963
        if briefcase(bc, p.random)? {
            message_box(p, Line::msg("str_05d0_0d4f"), Line::msg("str_05d0_1893")); // orig: 05D0:49AE-49B3
            let stolen = briefcase_stolen(bc, &mut g.start.players[i].money, p.random)?; // orig: 05D0:49BB-4A1D
            message_box(p, Line::msg("str_05d0_18c5"), Line::with("str_05d0_18c9", vec![money(stolen, true)?])); // orig: 05D0:4A20-4A54
        } else if let Some(days) = shock(7, p.random) {
            doctor(p);
            g.calendar.hospital_days_left[i] = days; // orig: 05D0:4A9B
        }
        return Ok(ControlFlow::Break(Stop::Day)); // orig: 05D0:4A9F
    }
    message_box(p, row(caller), Line::msg("str_05d0_18da")); // orig: 05D0:4AA2-4AB1
    let back = land_deal(fare, offer, &mut g.start.players[i], p.random)?;
    message_box(p, Line::msg(SECRETARY), Line::with(RETURN_TICKET, vec![money(back, true)?])); // orig: 05D0:4B9B-4BCF
    Ok(ControlFlow::Break(Stop::Day)) // orig: 05D0:4BD7
}

/// What a dial key shows in the phone's display row (R41, R66): the character it types when the line rule allows it
/// (`is_line_char`, R29, so «№» is not shown), otherwise «·».
fn typed(key: Key) -> char {
    match key {
        Key::Char(c) if is_line_char(c) => c,
        _ => '·',
    }
}

/// Step 2, the seven keys (05D0:432C-44FB). Each key is first shown in the display row (R41, R66). A digit is lit, beeps and is
/// compared; a key outside '0'..'9' (the set at 05D0:1662) is not compared and dials as a right digit (F2). A wrong digit shows
/// «Вы неправильно набрали номер» and repeats the wrong-number tone until a key is waiting, which it leaves for the main loop
/// (05D0:44EA). Returns whether the number was dialled.
fn dial(sound_on: bool, number: &[u8; 7], p: &mut Ports) -> bool {
    for (place, &want) in (1..).zip(number) {
        let key = wait_for_key(p.input);
        p.presenter.show(View::PhoneTyped { place, key: typed(key) });
        let Key::Char(c @ '0'..='9') = key else {
            continue; // orig: 05D0:4337-434F
        };
        let digit = c as u8 - b'0';
        p.presenter.show(View::PhoneKey { digit, lit: true }); // orig: 05D0:4352-43B8
        if sound_on {
            p.speaker.sound(u16::from(c as u8) * 50); // orig: 05D0:43BD-43CF
        }
        p.clock.sleep(400); // orig: 05D0:43D8
        p.speaker.no_sound(); // orig: 05D0:43DD
        p.presenter.show(View::PhoneKey { digit, lit: false }); // orig: 05D0:43E2-443D
        if digit != want {
            p.presenter.show(View::WrongNumber); // orig: 05D0:4442-44BE
            loop {
                if sound_on {
                    p.speaker.sound(PHONE_HZ); // orig: 05D0:44C3-44CE
                }
                p.clock.sleep(600); // orig: 05D0:44D7
                p.speaker.no_sound(); // orig: 05D0:44DC
                p.clock.sleep(400); // orig: 05D0:44E5
                if p.input.key_pressed() {
                    return false; // orig: 05D0:44EA-44F1
                }
            }
        }
    }
    true
}
