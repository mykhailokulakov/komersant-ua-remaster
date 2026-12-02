//! Opens the default output device and plays the intro's first notes, the box click and the year-end run, then prints
//! whether the stream opened and ran (KOM-143: the device check on this Mac; the owner does the listening check).
//! Run: `cargo run -p adapter-sound --example probe`
use adapter_sound::PcSpeaker;
use app::ports::Speaker;
use std::thread::sleep;
use std::time::Duration;

struct Silent;
impl Speaker for Silent {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
}

fn main() {
    let mut s = match PcSpeaker::open(Box::new(Silent)) {
        Ok(s) => s,
        Err(e) => {
            println!("opened: no ({e})");
            std::process::exit(1);
        }
    };
    println!("opened: yes, {}", s.describe());
    let ms = |n| sleep(Duration::from_millis(n));
    for hz in [131, 147, 165, 147] {
        s.sound(hz); // the intro's notes 1, 3, 5, 3 in octave 3
        ms(80);
    }
    s.no_sound();
    ms(300);
    s.sound(1000); // the box click
    ms(2);
    s.no_sound();
    ms(300);
    for i in 1..=11u16 {
        s.sound((13 - i) * 100); // the year-end tones
        ms(100);
    }
    s.no_sound();
    ms(200);
    println!("after: {}, fell back to the bell: {}", s.describe(), s.failed());
}
