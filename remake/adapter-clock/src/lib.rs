#![deny(unsafe_code)]
use app::ports::{Clock, Timestamp};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
        timestamp(d.as_secs() as libc::time_t, d.subsec_millis() / 10)
    }
    fn sleep(&mut self, ms: u32) {
        let end = Instant::now() + Duration::from_millis(ms as u64);
        while let Some(left) = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) {
            std::thread::sleep(left);
        }
    }
}

fn timestamp(secs: libc::time_t, hundredths: u32) -> Timestamp {
    from_tm(&local_tm(secs), hundredths)
}

#[allow(unsafe_code)]
fn local_tm(secs: libc::time_t) -> libc::tm {
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        #[cfg(unix)]
        libc::localtime_r(&secs, &mut tm);
        #[cfg(windows)]
        if libc::localtime_s(&mut tm, &secs) != 0 {
            tm = std::mem::zeroed();
        }
        tm
    }
}

fn from_tm(tm: &libc::tm, hundredths: u32) -> Timestamp {
    Timestamp {
        year: (tm.tm_year + 1900) as u16,
        month: (tm.tm_mon + 1) as u8,
        day: tm.tm_mday as u8,
        hour: tm.tm_hour as u8,
        minute: tm.tm_min as u8,
        second: tm.tm_sec as u8,
        hundredths: hundredths as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TZ_LOCK: Mutex<()> = Mutex::new(());

    fn set_tz(tz: &str) {
        std::env::set_var("TZ", tz);
        #[cfg(windows)]
        #[allow(unsafe_code)]
        unsafe {
            let value = std::ffi::CString::new(tz).unwrap();
            assert_eq!(libc::putenv_s(c"TZ".as_ptr(), value.as_ptr()), 0);
        }
        #[cfg(unix)]
        extern "C" {
            fn tzset();
        }
        #[cfg(windows)]
        use libc::tzset;
        #[allow(unsafe_code)]
        unsafe {
            tzset()
        }
    }

    #[test]
    fn now_has_hundredths_that_vary() {
        let _g = TZ_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let c = SystemClock;
        let mut seen = std::collections::HashSet::new();
        for _ in 0..300 {
            let t = c.now();
            assert!(t.hundredths < 100 && (1..=12).contains(&t.month) && t.hour < 24);
            seen.insert(t.hundredths);
            std::thread::sleep(Duration::from_millis(3));
        }
        assert!(seen.len() > 1, "hundredths stuck at {seen:?}");
    }

    #[test]
    fn sleep_waits_at_least_ms() {
        let t = Instant::now();
        SystemClock.sleep(30);
        assert!(t.elapsed() >= Duration::from_millis(30));
    }

    #[test]
    fn day_walk_matches_an_independent_calendar() {
        let _g = TZ_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_tz("UTC0");
        let leap = |y: u16| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let (mut y, mut m, mut d) = (1970u16, 1u8, 1u8);
        let mut secs: libc::time_t = 0;
        while y < 2200 {
            let t = timestamp(secs, 0);
            assert_eq!((t.year, t.month, t.day, t.hour), (y, m, d, 0), "at {secs}");
            let dim = [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1];
            d += 1;
            if d > dim {
                d = 1;
                m += 1;
            }
            if m > 12 {
                m = 1;
                y += 1;
            }
            secs += 86400;
        }
    }

    #[test]
    fn local_zone_moves_the_date_and_keeps_hundredths() {
        let _g = TZ_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_tz("EET-2");
        let t = timestamp(951863405, 7);
        assert_eq!((t.year, t.month, t.day, t.hour, t.minute, t.second, t.hundredths), (2000, 3, 1, 0, 30, 5, 7));
    }

    #[cfg(windows)]
    #[test]
    fn a_time_localtime_s_refuses_gives_a_zeroed_tm() {
        let _g = TZ_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_tz("UTC0");
        let tm = local_tm(-1);
        let fields = [tm.tm_sec, tm.tm_min, tm.tm_hour, tm.tm_mday, tm.tm_mon, tm.tm_year, tm.tm_wday, tm.tm_yday, tm.tm_isdst];
        assert_eq!(fields, [0; 9]);
    }
}
