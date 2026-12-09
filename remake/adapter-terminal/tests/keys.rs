use adapter_terminal::keys::{is_other_byte, press, Press};
use app::ports::Key;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

fn ev(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn keys_map_to_the_original_codes() {
    let table: [(KeyCode, u8, Key); 16] = [
        (KeyCode::F(1), 0xBB, Key::F(1)),
        (KeyCode::F(2), 0xBC, Key::F(2)),
        (KeyCode::F(3), 0xBD, Key::F(3)),
        (KeyCode::F(4), 0xBE, Key::F(4)),
        (KeyCode::F(5), 0xBF, Key::F(5)),
        (KeyCode::F(6), 0xC0, Key::F(6)),
        (KeyCode::F(7), 0xC1, Key::F(7)),
        (KeyCode::F(8), 0xC2, Key::F(8)),
        (KeyCode::F(9), 0xC3, Key::F(9)),
        (KeyCode::F(10), 0xC4, Key::F(10)),
        (KeyCode::Home, 0xC7, Key::Home),
        (KeyCode::Delete, 0xD3, Key::Del),
        (KeyCode::Esc, 0x1B, Key::Esc),
        (KeyCode::Enter, 0x0D, Key::Enter),
        (KeyCode::Backspace, 0x08, Key::Backspace),
        (KeyCode::Char('Ї'), 0, Key::Char('Ї')),
    ];
    for (code, original, key) in table {
        assert_eq!(press(ev(code)), Some(Press::Key(key)), "{code:?}");
        if let Key::F(n) = key {
            assert_eq!(0xBA + n, original, "F{n}");
        }
    }
}

#[test]
fn other_keys_give_nothing_and_ctrl_c_interrupts() {
    for code in [KeyCode::F(11), KeyCode::F(12), KeyCode::Char('\u{1b}')] {
        assert_eq!(press(ev(code)), None, "{code:?}");
    }
    for (code, m) in [
        (KeyCode::Char('a'), KeyModifiers::SUPER),
        (KeyCode::Up, KeyModifiers::ALT),
        (KeyCode::Up, KeyModifiers::CONTROL),
        (KeyCode::Char('a'), KeyModifiers::CONTROL | KeyModifiers::ALT),
    ] {
        assert_eq!(press(KeyEvent::new(code, m)), None, "{m:?} {code:?}");
    }
    assert_eq!(press(KeyEvent::new_with_kind(KeyCode::Enter, KeyModifiers::NONE, KeyEventKind::Release)), None);
    assert_eq!(press(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)), Some(Press::Interrupt));
    assert_eq!(press(KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT)), Some(Press::Key(Key::Char('A'))));
}

#[test]
fn any_key_reads_get_the_original_codes() {
    let plain: [(KeyCode, u8); 9] = [
        (KeyCode::Up, 0xC8),
        (KeyCode::Down, 0xD0),
        (KeyCode::Left, 0xCB),
        (KeyCode::Right, 0xCD),
        (KeyCode::Insert, 0xD2),
        (KeyCode::End, 0xCF),
        (KeyCode::PageUp, 0xC9),
        (KeyCode::PageDown, 0xD1),
        (KeyCode::BackTab, 0x8F),
    ];
    let ctrl: [(KeyCode, u8); 9] = [
        (KeyCode::Char('a'), 0x01),
        (KeyCode::Char('j'), 0x0A),
        (KeyCode::Char('z'), 0x1A),
        (KeyCode::F(1), 0xDE),
        (KeyCode::F(10), 0xE7),
        (KeyCode::Left, 0xF3),
        (KeyCode::Right, 0xF4),
        (KeyCode::End, 0xF5),
        (KeyCode::Home, 0xF7),
    ];
    let alt: [(KeyCode, u8); 8] = [
        (KeyCode::Char('q'), 0x90),
        (KeyCode::Char('a'), 0x9E),
        (KeyCode::Char('M'), 0xB2),
        (KeyCode::Char('1'), 0xF8),
        (KeyCode::Char('8'), 0xFF),
        (KeyCode::F(1), 0xE8),
        (KeyCode::F(10), 0xF1),
        (KeyCode::Char('l'), 0xA6),
    ];
    let shift: [(KeyCode, u8); 2] = [(KeyCode::F(1), 0xD4), (KeyCode::F(10), 0xDD)];
    for (m, table) in [
        (KeyModifiers::NONE, &plain[..]),
        (KeyModifiers::CONTROL, &ctrl[..]),
        (KeyModifiers::ALT, &alt[..]),
        (KeyModifiers::SHIFT, &shift[..]),
    ] {
        for &(code, byte) in table {
            assert_eq!(press(KeyEvent::new(code, m)), Some(Press::Key(Key::Other(byte))), "{m:?} {code:?}");
        }
    }
}

#[test]
fn shift_f_keys_are_not_commands() {
    for n in 1..=10 {
        assert_eq!(press(KeyEvent::new(KeyCode::F(n), KeyModifiers::SHIFT)), Some(Press::Key(Key::Other(0xD3 + n))), "Shift+F{n}");
    }
}

#[test]
fn ctrl_i_m_alt_p_z_and_ctrl_pgdn_get_their_codes() {
    let ctrl = |c| KeyEvent::new(c, KeyModifiers::CONTROL);
    let alt = |c| KeyEvent::new(c, KeyModifiers::ALT);
    let table = [
        (ctrl(KeyCode::Char('i')), Key::Home),
        (ctrl(KeyCode::Char('m')), Key::Enter),
        (alt(KeyCode::Char('p')), Key::Other(0x99)),
        (alt(KeyCode::Char('z')), Key::Other(0xAC)),
        (ctrl(KeyCode::PageDown), Key::Other(0xF6)),
    ];
    for (ev, key) in table {
        assert_eq!(press(ev), Some(Press::Key(key)), "{ev:?}");
    }
}

#[test]
fn the_other_bios_chords_get_their_codes() {
    let ctrl = |c| KeyEvent::new(c, KeyModifiers::CONTROL);
    let table = [
        (ctrl(KeyCode::Char('\\')), Key::Other(0x1C)),
        (ctrl(KeyCode::Char('4')), Key::Other(0x1C)),
        (ctrl(KeyCode::Char(']')), Key::Other(0x1D)),
        (ctrl(KeyCode::Char('5')), Key::Other(0x1D)),
        (ctrl(KeyCode::Char('6')), Key::Other(0x1E)),
        (ctrl(KeyCode::Char('^')), Key::Other(0x1E)),
        (ctrl(KeyCode::Char('-')), Key::Other(0x1F)),
        (ctrl(KeyCode::Char('7')), Key::Other(0x1F)),
        (ctrl(KeyCode::Char('2')), Key::Other(0x83)),
        (ctrl(KeyCode::Char('@')), Key::Other(0x83)),
        (KeyEvent::new(KeyCode::Char(' '), KeyModifiers::ALT), Key::Char(' ')),
        (ctrl(KeyCode::Enter), Key::Other(0x0A)),
        (ctrl(KeyCode::Backspace), Key::Other(0x7F)),
    ];
    for (ev, key) in table {
        assert_eq!(press(ev), Some(Press::Key(key)), "{ev:?}");
    }
    assert_eq!(press(ctrl(KeyCode::Char(' '))), None);
}

#[test]
fn chords_above_7fh_give_nothing() {
    for (code, m) in [
        (KeyCode::Char('9'), KeyModifiers::ALT),
        (KeyCode::Char('0'), KeyModifiers::ALT),
        (KeyCode::Char('-'), KeyModifiers::ALT),
        (KeyCode::Char('='), KeyModifiers::ALT),
        (KeyCode::PageUp, KeyModifiers::CONTROL),
    ] {
        assert_eq!(press(KeyEvent::new(code, m)), None, "{m:?} {code:?}");
    }
}

#[test]
fn tab_is_home_and_ctrl_h_is_backspace() {
    assert_eq!(press(ev(KeyCode::Tab)), Some(Press::Key(Key::Home)));
    assert_eq!(press(KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL)), Some(Press::Key(Key::Backspace)));
    assert_eq!(press(ev(KeyCode::Backspace)), Some(Press::Key(Key::Backspace)));
}

#[test]
fn is_other_byte_is_the_set_press_gives() {
    let named = [
        KeyCode::Backspace, KeyCode::Enter, KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down, KeyCode::Home,
        KeyCode::End, KeyCode::PageUp, KeyCode::PageDown, KeyCode::Tab, KeyCode::BackTab, KeyCode::Delete, KeyCode::Insert,
        KeyCode::Esc,
    ];
    let codes = named.into_iter().chain((1..=12).map(KeyCode::F)).chain((' '..='~').chain(['Ї', 'й']).map(KeyCode::Char));
    let mods = [KeyModifiers::SHIFT, KeyModifiers::CONTROL, KeyModifiers::ALT, KeyModifiers::SUPER];
    let mut given = [false; 256];
    for code in codes {
        for mask in 0..16 {
            let m = (0..4).filter(|i| mask >> i & 1 == 1).fold(KeyModifiers::NONE, |m, i| m | mods[i]);
            if let Some(Press::Key(Key::Other(b))) = press(KeyEvent::new(code, m)) {
                given[usize::from(b)] = true;
            }
        }
    }
    for b in 0..=255u8 {
        assert_eq!(given[usize::from(b)], is_other_byte(b), "{b:#04X}");
    }
}
