use crate::draw::Canvas;
use crate::guard;
use crate::keys::{press, Press};
use crate::screen::{Cell, Screen, COLS, ROWS};
use app::ports::{CrtLine, Key, Messages, PlayerInput, Presenter, RandomSource, Speaker, View, NO_LIMIT};
use crossterm::cursor::MoveTo;
use crossterm::event::{self, Event};
use crossterm::style::{Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor};
use crossterm::QueueableCommand;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Duration;

const TRANSITION_STEP: Duration = Duration::from_millis(50);

const SHADOW_DELAY: Duration = Duration::from_millis(50);

struct State {
    canvas: Canvas,
    messages: Box<dyn Messages>,
    out: Box<dyn Write>,
    main: Option<Screen>,
    pending: VecDeque<Key>,
}

impl State {
    fn show_frames(&mut self, frames: Vec<Screen>, each: Duration) {
        for frame in frames {
            let _ = render(&frame, &mut self.out);
            std::thread::sleep(each);
        }
    }

    fn draw(&mut self) {
        let _ = render(&self.canvas.screen, &mut self.out);
    }
}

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
    pub fn speaker(&self) -> TerminalSpeaker {
        TerminalSpeaker { terminal: self.clone(), sounding: false, on: true }
    }
    fn bell(&self) {
        let mut s = self.0.borrow_mut();
        let _ = s.out.write_all(b"\x07").and_then(|_| s.out.flush());
    }
    pub fn set_transition_mode(&self, mode: u8) {
        self.0.borrow_mut().canvas.transition_mode = mode;
    }
    pub fn set_pause_random(&self, random: Box<dyn RandomSource>) {
        self.0.borrow_mut().canvas.pause_random = Some(random);
    }
    pub fn save_main(&self) {
        let mut s = self.0.borrow_mut();
        s.main = Some(s.canvas.screen.clone());
    }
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
            canvas.screen.write(&format!("{e:?}"));
        }
        let frames = std::mem::take(&mut s.canvas.frames);
        s.show_frames(frames, TRANSITION_STEP);
        let shadows = s.canvas.screen.take_shadow_frames();
        s.show_frames(shadows, SHADOW_DELAY);
        s.draw();
    }
}

pub struct TerminalSpeaker {
    terminal: Terminal,
    sounding: bool,
    on: bool,
}

impl Speaker for TerminalSpeaker {
    fn sound(&mut self, hz: u16) {
        if self.on && hz > 18 && !self.sounding {
            self.sounding = true;
            self.terminal.bell();
        }
    }
    fn no_sound(&mut self) {
        self.sounding = false;
    }
    fn beep(&mut self) {
        if self.on {
            self.terminal.bell();
        }
    }
    fn set_on(&mut self, on: bool) {
        self.on = on;
    }
}

pub struct TerminalInput(Terminal, CrtLine);

impl TerminalInput {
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
                Err(e) => key_read_failed(e),
            }
        }
    }

    fn after_key(&mut self) {
        let mut s = self.0 .0.borrow_mut();
        if s.canvas.under_box.is_some() {
            let frames = s.canvas.closing_frames();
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

    fn read_line(&mut self, max: usize) -> String {
        {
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

fn key_read_failed(e: std::io::Error) -> ! {
    guard::restore();
    panic!("the key read failed: {e}");
}

fn interrupt() -> ! {
    guard::restore();
    std::process::exit(130);
}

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
const MIN_TEXT_CONTRAST: f64 = 4.5;
const MIN_GRAPHICS_CONTRAST: f64 = 3.0;

fn luminance(c: u8) -> f64 {
    let channel = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    let [r, g, b] = VGA[usize::from(c & 15)];
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

fn contrast(a: u8, b: u8) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn rgb_distance(a: u8, b: u8) -> i32 {
    let (p, q) = (VGA[usize::from(a & 15)], VGA[usize::from(b & 15)]);
    p.iter().zip(q).map(|(&u, v)| (i32::from(u) - i32::from(v)).pow(2)).sum()
}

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

pub fn blinks(c: Cell) -> bool {
    c.fg & 0x80 != 0
}

pub fn drawn_fg(c: Cell) -> u8 {
    if c.original_colour { c.fg } else { readable(c.fg, c.bg, c.ch) }
}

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

    struct NoMessages;
    impl Messages for NoMessages {
        fn text(&self, id: MessageId, _: &[Param]) -> Result<String, MessageError> {
            panic!("no message is looked up here, {id:?} was")
        }
        fn param(&self, p: &Param) -> Result<String, MessageError> {
            panic!("no parameter is looked up here, {p:?} was")
        }
    }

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
                    chars.by_ref().find(|c| c.is_ascii_alphabetic());
                } else {
                    text.push(c);
                }
            }
            f.1.push(text);
            Ok(())
        }
    }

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

    #[test]
    fn a_failed_key_read_panics_with_the_io_error() {
        let p = std::panic::catch_unwind(|| key_read_failed(std::io::Error::other("the tty went away"))).expect_err("it panics");
        assert_eq!(p.downcast_ref::<String>().map(String::as_str), Some("the key read failed: the tty went away"));
    }
}
