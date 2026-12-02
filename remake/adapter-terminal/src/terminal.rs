//! `Presenter` and `PlayerInput` on a crossterm terminal. The two handles share one canvas, so a `MessageBox` drawn by the
//! presenter is taken down when the input reads its key.
use crate::draw::Canvas;
use crate::guard;
use crate::keys::{press, Press};
use crate::screen::{Cell, Screen, COLS, ROWS};
use app::ports::{CrtLine, Key, Messages, PlayerInput, Presenter, RandomSource, SoundCue, Speaker, View, NO_LIMIT};
use crossterm::cursor::MoveTo;
use crossterm::event::{self, Event};
use crossterm::style::{Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor};
use crossterm::QueueableCommand;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Duration;

/// ScreenTransition's step, `Delay(50)` (0AB6:0881-0895, the third argument 32h).
const TRANSITION_STEP: Duration = Duration::from_millis(50);

/// `DrawWindowBox`'s ungated `Delay(50)` in its shadow branch (0DB6:07A3), during which the box's frame shows before its title
/// and inside.
const SHADOW_DELAY: Duration = Duration::from_millis(50);

struct State {
    canvas: Canvas,
    messages: Box<dyn Messages>,
    out: Box<dyn Write>,
    /// The main loop's saved screen (0000:5B54-5B67), put back after each key's action (0000:5CAF-5CC2).
    main: Option<Screen>,
    /// Keys already read from the terminal and kept for the next reads: the one `key_pressed` found (the tests queue more).
    pending: VecDeque<Key>,
}

impl State {
    /// Each of `frames` on the terminal for `each`.
    fn show_frames(&mut self, frames: Vec<Screen>, each: Duration) {
        for frame in frames {
            let _ = render(&frame, &mut self.out);
            std::thread::sleep(each);
        }
    }

    fn draw(&mut self) {
        // a terminal that cannot be written to has gone; the game cannot show anything more, and the next key read ends it
        let _ = render(&self.canvas.screen, &mut self.out);
    }
}

/// The terminal adapter. `presenter()` and `input()` are two handles on it.
#[derive(Clone)]
pub struct Terminal(Rc<RefCell<State>>);

impl Terminal {
    pub fn new(messages: Box<dyn Messages>, out: Box<dyn Write>) -> Self {
        Terminal(Rc::new(RefCell::new(State { canvas: Canvas::default(), messages, out, main: None, pending: VecDeque::new() })))
    }
    pub fn presenter(&self) -> TerminalPresenter {
        TerminalPresenter(self.clone())
    }
    pub fn input(&self) -> TerminalInput {
        TerminalInput(self.clone(), CrtLine::default())
    }
    /// The bell as the speaker, for a Mac with no audio device (KOM-143).
    pub fn speaker(&self) -> TerminalSpeaker {
        TerminalSpeaker { terminal: self.clone(), sounding: false }
    }
    fn bell(&self) {
        let mut s = self.0.borrow_mut();
        // a terminal that cannot be written to has gone, as in `State::draw`
        let _ = s.out.write_all(b"\x07").and_then(|_| s.out.flush());
    }
    /// ScreenTransition's mode for the opening picture, 1 to 10 (`Random(10) + 1`, 0AB6:088B), drawn by the composition root
    /// from the intro's own generator (`spec/departures.md`, Clock seed).
    pub fn set_transition_mode(&self, mode: u8) {
        self.0.borrow_mut().canvas.transition_mode = mode;
    }
    /// The pause's own generator for its decoration, drawn by the composition root (`spec/departures.md`, Pause screen draws).
    pub fn set_pause_random(&self, random: Box<dyn RandomSource>) {
        self.0.borrow_mut().canvas.pause_random = Some(random);
    }
    /// MAIN's `Move(B800:0, main_screen_save, 4000)` after the tick (0000:5B54-5B67).
    pub fn save_main(&self) {
        let mut s = self.0.borrow_mut();
        s.main = Some(s.canvas.screen.clone());
    }
    /// MAIN's `Move(main_screen_save, B800:0, 4000)` after the key's action (0000:5CAF-5CC2).
    pub fn restore_main(&self) {
        let mut s = self.0.borrow_mut();
        if let Some(main) = s.main.take() {
            s.canvas.screen = main;
            s.draw();
        }
    }
}

pub struct TerminalPresenter(Terminal);

impl Presenter for TerminalPresenter {
    fn show(&mut self, view: View) {
        let mut s = self.0 .0.borrow_mut();
        let State { canvas, messages, .. } = &mut *s;
        if let Err(e) = canvas.show(&view, messages.as_ref()) {
            // an id the catalogue lacks is a fault the catalogue tests catch; show it rather than stop the game
            canvas.screen.write(&format!("{e:?}"));
        }
        // ScreenTransition's steps, each shown for its `Delay(50)` (0AB6:0881-0895); the presenter paces them, as the use case
        // does not know the mode (`spec/departures.md`, Clock seed)
        let frames = std::mem::take(&mut s.canvas.frames);
        s.show_frames(frames, TRANSITION_STEP);
        let shadows = s.canvas.screen.take_shadow_frames();
        s.show_frames(shadows, SHADOW_DELAY);
        s.draw();
    }
    /// `Beep` is `Write(#7)` (0DB6:01BC), the terminal's bell.
    fn cue(&mut self, _cue: SoundCue) {
        self.0.bell();
    }
}

/// `Speaker` on the terminal: one bell each time sound starts from silence (`spec/departures.md`, Sound).
pub struct TerminalSpeaker {
    terminal: Terminal,
    sounding: bool,
}

impl Speaker for TerminalSpeaker {
    fn sound(&mut self, hz: u16) {
        // `Crt.Sound` leaves the speaker as it was for 18 Hz or less (1400:02D2)
        if hz > 18 && !self.sounding {
            self.sounding = true;
            self.terminal.bell();
        }
    }
    fn no_sound(&mut self) {
        self.sounding = false;
    }
}

/// The game's input, with `Input`'s buffer (`CrtLine`) that every line read shares (1400:0391).
pub struct TerminalInput(Terminal, CrtLine);

impl TerminalInput {
    /// The next key the game reads within `wait`, or `None` after it. Ctrl-C restores the terminal and ends the program.
    fn key(&mut self, wait: Option<Duration>) -> Option<Key> {
        if let Some(k) = self.0 .0.borrow_mut().pending.pop_front() {
            return Some(k);
        }
        loop {
            let ready = match wait {
                None => true,
                Some(d) => event::poll(d).unwrap_or(false),
            };
            if !ready {
                return None;
            }
            match event::read() {
                Ok(Event::Key(ev)) => match press(ev) {
                    Some(Press::Key(k)) => return Some(k),
                    Some(Press::Interrupt) => interrupt(),
                    None if wait.is_some() => return None,
                    None => {}
                },
                Ok(_) => {}
                Err(_) => {
                    guard::restore();
                    std::process::exit(1);
                }
            }
        }
    }

    fn after_key(&mut self) {
        let mut s = self.0 .0.borrow_mut();
        if s.canvas.under_box.is_some() {
            let frames = s.canvas.closing_frames(); // orig: 0DB6:0A5D
            s.show_frames(frames, SHADOW_DELAY);
            s.canvas.close_box();
            s.draw();
        }
    }

    fn echo(&mut self, f: impl FnOnce(&mut Screen)) {
        let mut s = self.0 .0.borrow_mut();
        f(&mut s.canvas.screen);
        s.draw();
    }
}

impl PlayerInput for TerminalInput {
    fn next_key(&mut self, wait_ms: u32) -> Option<Key> {
        let wait = (wait_ms != NO_LIMIT).then(|| Duration::from_millis(u64::from(wait_ms)));
        let key = self.key(wait);
        if key.is_some() {
            self.after_key();
        }
        key
    }

    /// Crt's input line (1400:0391) with its echo, one `edit_line` step per key.
    fn read_line(&mut self, max: usize) -> String {
        {
            // the cleared row is on screen before the first key is waited for, as ClrEol runs before ReadLn (0DB6:0091, 0DB6:0264)
            let mut s = self.0 .0.borrow_mut();
            s.canvas.start_entry();
            s.draw();
        }
        let mut line = std::mem::take(&mut self.1);
        line.start();
        loop {
            let Some(key) = self.key(None) else { continue };
            let mut done = false;
            self.echo(|s| done = edit_line(&mut line, key, max, s));
            if done {
                let text = line.line();
                self.1 = line;
                return text;
            }
        }
    }

    /// Drops the keys typed so far, except Ctrl-C, which still ends the game (KOM-141 B1).
    fn flush(&mut self) {
        self.0 .0.borrow_mut().pending.clear();
        while event::poll(Duration::ZERO).unwrap_or(false) {
            if let Ok(Event::Key(ev)) = event::read() {
                if press(ev) == Some(Press::Interrupt) {
                    interrupt();
                }
            }
        }
    }

    /// `Crt.KeyPressed`: reads events already typed, without waiting, until one is a key the game reads; that key is kept for
    /// the next read. Ctrl-C still ends the game.
    fn key_pressed(&mut self) -> bool {
        if !self.0 .0.borrow().pending.is_empty() {
            return true;
        }
        while event::poll(Duration::ZERO).unwrap_or(false) {
            if let Ok(Event::Key(ev)) = event::read() {
                match press(ev) {
                    Some(Press::Key(k)) => {
                        self.0 .0.borrow_mut().pending.push_back(k);
                        return true;
                    }
                    Some(Press::Interrupt) => interrupt(),
                    None => {}
                }
            }
        }
        false
    }

    fn input_line(&mut self) -> &mut CrtLine {
        &mut self.1
    }
}

/// Ctrl-C: the terminal is put back and the game ends with 130, as a shell reports SIGINT.
fn interrupt() -> ! {
    guard::restore();
    std::process::exit(130);
}

/// One key of Crt's input line (1400:0391, `CrtLine`) and its echo on `screen`: erased characters are backed over, added ones
/// written, and Enter starts a new row (returns true).
pub fn edit_line(line: &mut CrtLine, key: Key, max: usize, screen: &mut Screen) -> bool {
    let before: Vec<char> = line.line().chars().collect();
    let done = line.key(key, max);
    if done {
        screen.newline();
        return true;
    }
    let after: Vec<char> = line.line().chars().collect();
    let kept = before.iter().zip(&after).take_while(|(a, b)| a == b).count();
    (kept..before.len()).for_each(|_| screen.back());
    after[kept..].iter().for_each(|c| screen.write(&c.to_string()));
    false
}

/// The CGA colour `c` (0 to 15) in the terminal's sixteen.
pub fn colour(c: u8) -> Color {
    const CGA: [Color; 16] = [
        Color::Black,
        Color::DarkBlue,
        Color::DarkGreen,
        Color::DarkCyan,
        Color::DarkRed,
        Color::DarkMagenta,
        Color::DarkYellow,
        Color::Grey,
        Color::DarkGrey,
        Color::Blue,
        Color::Green,
        Color::Cyan,
        Color::Red,
        Color::Magenta,
        Color::Yellow,
        Color::White,
    ];
    CGA[usize::from(c & 15)]
}

/// The sixteen CGA colours as the standard VGA text palette's RGB, the palette the contrast is judged in (R33).
const VGA: [[u8; 3]; 16] = [
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0xAA],
    [0x00, 0xAA, 0x00],
    [0x00, 0xAA, 0xAA],
    [0xAA, 0x00, 0x00],
    [0xAA, 0x00, 0xAA],
    [0xAA, 0x55, 0x00],
    [0xAA, 0xAA, 0xAA],
    [0x55, 0x55, 0x55],
    [0x55, 0x55, 0xFF],
    [0x55, 0xFF, 0x55],
    [0x55, 0xFF, 0xFF],
    [0xFF, 0x55, 0x55],
    [0xFF, 0x55, 0xFF],
    [0xFF, 0xFF, 0x55],
    [0xFF, 0xFF, 0xFF],
];
const LIGHT_GREY: u8 = 7;
/// WCAG 1.4.3 for text, 1.4.11 for non-text graphics.
const MIN_TEXT_CONTRAST: f64 = 4.5;
const MIN_GRAPHICS_CONTRAST: f64 = 3.0;

/// WCAG 2.x relative luminance of CGA colour `c`.
fn luminance(c: u8) -> f64 {
    let channel = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    let [r, g, b] = VGA[usize::from(c & 15)];
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// WCAG 1.4.3 contrast ratio of two CGA colours.
fn contrast(a: u8, b: u8) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn rgb_distance(a: u8, b: u8) -> i32 {
    let (p, q) = (VGA[usize::from(a & 15)], VGA[usize::from(b & 15)]);
    p.iter().zip(q).map(|(&u, v)| (i32::from(u) - i32::from(v)).pow(2)).sum()
}

/// The foreground drawn for `ch` in `fg` on `bg` (`spec/departures.md`, Readable colours, R33): `fg` if it reaches the
/// minimum, else light grey if that does, else the passing colour nearest to `fg` in RGB. The minimum is 4.5:1 for text and
/// 3:1 for box-drawing and block characters (U+2500 to U+259F: frames, `▒`, chart bars).
pub fn readable(fg: u8, bg: u8, ch: char) -> u8 {
    let min = if ('\u{2500}'..='\u{259f}').contains(&ch) { MIN_GRAPHICS_CONTRAST } else { MIN_TEXT_CONTRAST };
    let passes = |c: u8| contrast(c, bg) >= min;
    if passes(fg) {
        fg
    } else if passes(LIGHT_GREY) {
        LIGHT_GREY
    } else {
        (0..16).filter(|&c| passes(c)).min_by_key(|&c| (rgb_distance(c, fg), c)).unwrap_or(fg)
    }
}

/// Whether `render` draws `c` blinking: bit 7 of its `TextColor`, as the original sets it at its three sites: the pause (8Fh,
/// 0000:595B), the phone's wrong number (82h, 05D0:4467) and the slot machine's loss (84h, 0DB6:383A).
pub fn blinks(c: Cell) -> bool {
    c.fg & 0x80 != 0
}

/// The foreground `render` draws for `c`: its own if it keeps the original colour (R47, R50), else `readable`'s.
pub fn drawn_fg(c: Cell) -> u8 {
    if c.original_colour { c.fg } else { readable(c.fg, c.bg, c.ch) }
}

/// Writes the whole screen to `out`, row by row, changing colours only where they change.
pub fn render(screen: &Screen, out: &mut dyn Write) -> io::Result<()> {
    for row in 1..=ROWS {
        out.queue(MoveTo(0, u16::from(row) - 1))?;
        let mut col = 1;
        while col <= COLS {
            let drawn = |c: Cell| (drawn_fg(c), c.bg, blinks(c));
            let (fg, bg, blink) = drawn(screen.cell(col, row));
            let mut run = String::new();
            while col <= COLS && drawn(screen.cell(col, row)) == (fg, bg, blink) {
                run.push(screen.cell(col, row).ch);
                col += 1;
            }
            if blink {
                out.queue(SetAttribute(Attribute::SlowBlink))?;
            }
            out.queue(SetForegroundColor(colour(fg)))?.queue(SetBackgroundColor(colour(bg)))?.queue(Print(run))?;
            if blink {
                out.queue(SetAttribute(Attribute::NoBlink))?;
            }
        }
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use app::ports::{MessageError, MessageId, Param};

    /// The read below draws no message, so a lookup is a fault in the test.
    struct NoMessages;
    impl Messages for NoMessages {
        fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
            panic!("no message is looked up here, {id:?} was")
        }
        fn param(&self, p: &Param) -> Result<String, MessageError> {
            panic!("no parameter is looked up here, {p:?} was")
        }
    }

    /// Every frame `render` writes, one per flush, as the text it prints with the escape sequences left out.
    #[derive(Clone, Default)]
    struct Frames(Rc<RefCell<(String, Vec<String>)>>);
    impl Write for Frames {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().0.push_str(std::str::from_utf8(buf).expect("render writes UTF-8"));
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            let mut f = self.0.borrow_mut();
            let raw = std::mem::take(&mut f.0);
            let mut text = String::new();
            let mut chars = raw.chars();
            while let Some(c) = chars.next() {
                if c == '\x1b' {
                    // CSI: ESC '[' parameters, ended by a letter
                    chars.by_ref().find(|c| c.is_ascii_alphabetic());
                } else {
                    text.push(c);
                }
            }
            f.1.push(text);
            Ok(())
        }
    }

    /// R28: the stubs refuse what this test never gives them.
    #[test]
    #[should_panic(expected = "no message is looked up here")]
    fn no_messages_refuses_a_text_lookup() {
        let _ = NoMessages.text(MessageId("ds_0108"), &[]);
    }

    #[test]
    #[should_panic(expected = "no parameter is looked up here")]
    fn no_messages_refuses_a_parameter_lookup() {
        let _ = NoMessages.param(&Param::Text("x".into()));
    }

    #[test]
    #[should_panic(expected = "render writes UTF-8")]
    fn frames_refuse_bytes_that_are_not_utf8() {
        let _ = Frames::default().write(&[0xff]);
    }

    /// KOM-237: one `Input` buffer under every line read (1400:0391). Ctrl-F (06h) in a bank line re-types the rest of the
    /// previous line, whether that was a bank line or a name typed through `input_line`, as the name editor types it.
    #[test]
    fn ctrl_f_re_types_the_previous_line_of_any_read() {
        let terminal = Terminal::new(Box::new(NoMessages), Box::new(Frames::default()));
        let mut input = terminal.input();
        let typed = |keys: &[Key]| terminal.0.borrow_mut().pending.extend(keys.iter().copied());
        typed(&[Key::Char('1'), Key::Char('2'), Key::Char('3'), Key::Enter]);
        assert_eq!(input.read_line(126), "123");
        typed(&[Key::Char('9'), Key::Other(0x06), Key::Enter]);
        assert_eq!(input.read_line(126), "923");
        input.input_line().start();
        for k in "hello".chars().map(Key::Char).chain([Key::Enter]) {
            input.input_line().key(k, 126);
        }
        typed(&[Key::Char('j'), Key::Other(0x06), Key::Enter]);
        assert_eq!(input.read_line(126), "jello");
    }

    /// KOM-187 review round 1, QUAL 1: `TerminalInput::read_line` itself puts the cleared row on the terminal before the first
    /// key's echo. The prompt is on row 25, so Enter's line feed scrolls the window and the frame after the echo no longer shows
    /// that row: only a frame drawn before the echo can show the prompt followed by blanks. A draw after the key is read but
    /// before its echo would pass too; the frames carry no time.
    #[test]
    fn the_cleared_row_is_drawn_before_the_first_key() {
        let frames = Frames::default();
        let terminal = Terminal::new(Box::new(NoMessages), Box::new(frames.clone()));
        {
            let mut s = terminal.0.borrow_mut();
            s.canvas.screen.goto(1, 25);
            s.canvas.screen.write("old text on row 25, right of the prompt");
            s.canvas.screen.goto(1, 25);
            s.canvas.screen.write("bet: ");
            s.draw();
            s.pending.push_back(Key::Enter);
        }
        assert_eq!(terminal.input().read_line(126), "");
        let row_25 = |f: &String| f.chars().skip(24 * usize::from(COLS)).collect::<String>();
        let rows: Vec<String> = frames.0.borrow().1.iter().map(row_25).collect();
        assert_eq!(rows[0], format!("bet: ext on row 25, right of the prompt{}", " ".repeat(41)), "the prompt over the old text");
        assert!(rows.contains(&format!("bet: {}", " ".repeat(75))), "a frame shows the prompt and the cleared row: {rows:?}");
        assert_eq!(rows.last().unwrap(), &" ".repeat(80), "after Enter the window scrolled");
    }
}
