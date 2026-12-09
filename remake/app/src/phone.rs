use crate::bankruptcy::{message_box, money, Ports};
use crate::daily_events::{is_yes, Stop, CITIES};
use crate::main_screen::{current, GameError, GameState};
use crate::ports::{is_line_char, wait_for_key, Key, Line, MessageId, View};
use crate::restaurant::wait_seconds;
use alloc::vec;
use core::ops::ControlFlow;
use domain::events::{briefcase, briefcase_stolen, crash, flight_back, hijack, land_deal, land_offer, phone_call, ring_count, shock, ticket};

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
const ADDRESS_FORMS: [MessageId; 5] = [MessageId("ds_109c"), MessageId("ds_10a7"), MessageId("ds_10b2"), MessageId("ds_10bd"), MessageId("ds_10c8")];
const COUNTRIES: [MessageId; 6] =
    [MessageId("ds_19e4"), MessageId("ds_19f7"), MessageId("ds_1a0a"), MessageId("ds_1a1d"), MessageId("ds_1a30"), MessageId("ds_1a43")];
const SECRETARY: &str = "str_05d0_0bd1";
const STEWARDESS: &str = "str_05d0_17ee";
const RETURN_TICKET: &str = "str_05d0_1873";
const PHONE_HZ: u16 = 600;

fn row(id: MessageId) -> Line {
    Line::of(id, vec![])
}

fn doctor(p: &mut Ports) {
    message_box(p, Line::msg("str_05d0_1112"), Line::msg("str_05d0_17b6"));
}

pub fn phone_call_check(g: &mut GameState, p: &mut Ports) -> Result<ControlFlow<Stop>, GameError> {
    let Some(call) = phone_call(p.random) else {
        return Ok(ControlFlow::Continue(()));
    };
    let caller = SURNAMES[usize::from(call.surname) - 1];
    let form = ADDRESS_FORMS[usize::from(call.form) - 1];
    let text = Line::msg("str_05d0_1607").then(row(form)).then(row(caller)).then(Line::msg("str_05d0_1613"));
    message_box(p, Line::msg(SECRETARY), text);
    p.presenter.show(View::Phone { surname: caller, number: call.number });
    if g.sound_on {
        p.speaker.sound(PHONE_HZ);
    }
    if !dial(g.sound_on, &call.number, p) {
        return Ok(ControlFlow::Break(Stop::Day));
    }
    let rings = ring_count(p.random);
    for _ in 0..rings {
        if g.sound_on {
            p.speaker.sound(PHONE_HZ);
        }
        wait_seconds(g, p, 1);
        p.speaker.no_sound();
        wait_seconds(g, p, 2);
    }
    let i = current(g);
    let Some(offer) = land_offer(rings, g.start.players[i].money, g.start.market.land_price, p.random)? else {
        message_box(p, Line::msg(SECRETARY), Line::msg("str_05d0_16af"));
        return Ok(ControlFlow::Break(Stop::Day));
    };
    let text = Line::with("str_05d0_16bf", vec![money(offer.acres, false)?]).then(Line::with("str_05d0_16d5", vec![money(offer.price, true)?]));
    message_box(p, row(caller), text);
    let city = CITIES[usize::from(offer.city) - 1];
    let key = message_box(p, row(caller), Line::msg("str_05d0_16e5").then(row(city)).then(Line::msg("str_05d0_16f0")));
    if !is_yes(key) {
        return Ok(ControlFlow::Break(Stop::Day));
    }
    let bc = g.start.players[i].rating;
    let fare = ticket(bc, &mut g.start.players[i].money, p.random)?;
    message_box(p, Line::msg(SECRETARY), Line::with("str_05d0_1717", vec![money(fare, true)?]));
    if g.sound_on {
        for k in 1..=100 {
            p.speaker.sound(40 * k);
            p.clock.sleep(10);
        }
    }
    wait_seconds(g, p, 2);
    p.speaker.no_sound();
    if crash(p.random) {
        message_box(p, Line::msg("str_05d0_172f"), Line::msg("str_05d0_1739"));
        message_box(p, Line::msg("str_05d0_176b"), Line::msg("str_05d0_1779"));
        wait_seconds(g, p, 1);
        message_box(p, Line::msg("str_05d0_1790"), Line::msg("str_05d0_179e"));
        if let Some(days) = shock(5, p.random) {
            doctor(p);
            g.calendar.hospital_days_left[i] = days;
        }
    }
    if let Some(country) = hijack(p.random) {
        message_box(p, Line::msg(STEWARDESS), Line::msg("str_05d0_17f9"));
        message_box(p, Line::msg(STEWARDESS), Line::msg("str_05d0_1830").then(row(COUNTRIES[usize::from(country) - 1])));
        let back = flight_back(bc, &mut g.start.players[i].money, p.random)?;
        message_box(p, row(caller), Line::msg("str_05d0_1845"));
        message_box(p, Line::msg(SECRETARY), Line::with(RETURN_TICKET, vec![money(back, true)?]));
        if briefcase(bc, p.random)? {
            message_box(p, Line::msg("str_05d0_0d4f"), Line::msg("str_05d0_1893"));
            let stolen = briefcase_stolen(bc, &mut g.start.players[i].money, p.random)?;
            message_box(p, Line::msg("str_05d0_18c5"), Line::with("str_05d0_18c9", vec![money(stolen, true)?]));
        } else if let Some(days) = shock(7, p.random) {
            doctor(p);
            g.calendar.hospital_days_left[i] = days;
        }
        return Ok(ControlFlow::Break(Stop::Day));
    }
    message_box(p, row(caller), Line::msg("str_05d0_18da"));
    let back = land_deal(fare, offer, &mut g.start.players[i], p.random)?;
    message_box(p, Line::msg(SECRETARY), Line::with(RETURN_TICKET, vec![money(back, true)?]));
    Ok(ControlFlow::Break(Stop::Day))
}

fn typed(key: Key) -> char {
    match key {
        Key::Char(c) if is_line_char(c) => c,
        _ => '·',
    }
}

fn dial(sound_on: bool, number: &[u8; 7], p: &mut Ports) -> bool {
    for (place, &want) in (1..).zip(number) {
        let key = wait_for_key(p.input);
        p.presenter.show(View::PhoneTyped { place, key: typed(key) });
        let Key::Char(c @ '0'..='9') = key else {
            continue;
        };
        let digit = c as u8 - b'0';
        p.presenter.show(View::PhoneKey { digit, lit: true });
        if sound_on {
            p.speaker.sound(u16::from(c as u8) * 50);
        }
        p.clock.sleep(400);
        p.speaker.no_sound();
        p.presenter.show(View::PhoneKey { digit, lit: false });
        if digit != want {
            p.presenter.show(View::WrongNumber);
            loop {
                if sound_on {
                    p.speaker.sound(PHONE_HZ);
                }
                p.clock.sleep(600);
                p.speaker.no_sound();
                p.clock.sleep(400);
                if p.input.key_pressed() {
                    return false;
                }
            }
        }
    }
    true
}
