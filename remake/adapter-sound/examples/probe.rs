use adapter_sound::PcSpeaker;
use app::ports::Speaker;
use std::thread::sleep;
use std::time::Duration;

struct Silent;
impl Speaker for Silent {
    fn sound(&mut self, _: u16) {}
    fn no_sound(&mut self) {}
    fn beep(&mut self) {}
    fn set_on(&mut self, _: bool) {}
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
        s.sound(hz);
        ms(80);
    }
    s.no_sound();
    ms(300);
    s.sound(1000);
    ms(2);
    s.no_sound();
    ms(300);
    for i in 1..=11u16 {
        s.sound((13 - i) * 100);
        ms(100);
    }
    s.no_sound();
    ms(200);
    println!("after: {}, fell back to the bell: {}", s.describe(), s.failed());
}
