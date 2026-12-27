//! When fasts are broken and pujas held.

use jiff::civil::date;
use nitya_panchang::lang::Lang;
use nitya_panchang::panchang::{Kept, Site, kept};
use nitya_panchang::puja::{Act, pujas};

fn delhi() -> Site {
    Site { lat: 28.6358, lon: 77.2245, tz: jiff::tz::TimeZone::get("Asia/Kolkata").unwrap() }
}

/// drikpanchang.com's times for New Delhi, read on 2026-12-27: the day it is
/// kept, what it is, what is done, and from when to when, as day, hour and
/// minute. The hard ones: fasts broken after noon, once Hari Vasara is over,
/// or before a tithi's early end.
#[test]
fn times_match_drikpanchang() {
    use Act::*;
    let known: &[(&str, &str, Act, &str, &str)] = &[
        ("2024-06-02", "Apara", BreakFast, "03 08:05", "03 08:10"),
        ("2025-06-06", "Nirjala", BreakFast, "07 13:44", "07 16:31"),
        ("2026-01-14", "Shattila", BreakFast, "15 07:15", "15 09:21"),
        ("2026-03-29", "Kamada", BreakFast, "30 06:14", "30 07:09"),
        ("2026-04-13", "Varuthini", BreakFast, "14 06:54", "14 08:31"),
        ("2026-07-10", "Yogini", BreakFast, "11 13:50", "11 16:36"),
        ("2026-12-04", "Utpanna", BreakFast, "05 06:59", "05 09:04"),
        ("2026-12-20", "Mokshada", BreakFast, "21 07:10", "21 09:13"),
        ("2027-12-09", "Mokshada", BreakFast, "10 13:16", "10 15:20"),
        ("2026-01-01", "Pradosh Vrat", Evening, "01 17:35", "01 20:19"),
        ("2026-03-01", "Pradosh Vrat", Evening, "01 18:21", "01 19:09"),
        ("2026-04-15", "Pradosh Vrat", Evening, "15 18:47", "15 21:00"),
        ("2026-02-15", "Maha Shivaratri", Midnight, "16 00:09", "16 01:01"),
        ("2026-09-04", "Krishna Janmashtami", Midnight, "04 23:57", "05 00:43"),
        ("2026-09-14", "Ganesh Chaturthi", Midday, "14 11:02", "14 13:31"),
        ("2027-09-04", "Ganesh Chaturthi", Midday, "04 11:04", "04 12:25"),
        ("2025-02-02", "Vasant Panchami", Morning, "02 07:09", "02 12:35"),
        ("2026-10-20", "Dussehra", Vijaya, "20 13:59", "20 14:45"),
        ("2024-08-19", "Raksha Bandhan", Rakhi, "19 13:30", "19 21:08"),
        ("2026-08-28", "Raksha Bandhan", Rakhi, "28 05:57", "28 09:48"),
        ("2025-10-20", "Diwali", Lakshmi, "20 19:08", "20 20:18"),
        ("2026-11-08", "Diwali", Lakshmi, "08 17:54", "08 19:50"),
        ("2027-10-29", "Diwali", Lakshmi, "29 18:34", "29 19:05"),
        ("2025-03-13", "Holika Dahan (Holi next day)", Fire, "13 23:26", "14 00:30"),
        ("2026-03-03", "Holika Dahan (Holi next day)", Fire, "03 18:22", "03 20:50"),
    ];
    let (site, en) = (delhi(), Lang::new("en"));
    let mut off = Vec::new();
    for (on, name, act, start, end) in known {
        let on: jiff::civil::Date = on.parse().unwrap();
        let named = |k: &Kept| match *k {
            Kept::Festival(i) => en.name("festivals", i),
            Kept::Ekadashi(i) => en.name("ekadashis", i),
            Kept::Pradosh => en.name("kept", 1),
            _ => "",
        };
        let (_, what) = kept(on, on, &site).into_iter().find(|(_, k)| named(k) == *name).expect(name);
        let p = pujas(on, what, &site).into_iter().find(|p| p.act == *act).expect(name);
        // The clock reading on or after the day it is kept.
        let theirs = |text: &str| {
            let n: Vec<i8> = text.split([' ', ':']).map(|n| n.parse().unwrap()).collect();
            let day = if n[0] == on.day() { on } else { on.tomorrow().unwrap() };
            assert_eq!(day.day(), n[0]);
            site.midnight(day) + f64::from(i32::from(n[1]) * 3600 + i32::from(n[2]) * 60)
        };
        let (a, b) = (p.start - theirs(start), p.end.unwrap() - theirs(end));
        println!("{on} {name}: {:.1} and {:.1} minutes off", a / 60.0, b / 60.0);
        // They leave out the seconds, and 14 seconds of arc of the lagna and tithi.
        if a.abs() > 180.0 || b.abs() > 180.0 {
            off.push(format!("{on} {name}: {:.1} and {:.1} minutes off", a / 60.0, b / 60.0));
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

/// Every one begins before it ends, on the day or the one after it, from the
/// equator to where the Sun doesn't rise.
#[test]
fn holds_everywhere() {
    let zone = |name| jiff::tz::TimeZone::get(name).unwrap();
    let sites = [
        delhi(),
        Site { lat: 27.7, lon: 85.32, tz: zone("Asia/Kathmandu") },
        Site { lat: -33.87, lon: 151.21, tz: zone("Australia/Sydney") },
        Site { lat: 40.71, lon: -74.0, tz: zone("America/New_York") },
        Site { lat: 59.91, lon: 10.75, tz: zone("Europe/Oslo") },
        Site { lat: 78.22, lon: 15.65, tz: zone("Arctic/Longyearbyen") },
    ];
    for site in &sites {
        for year in [1901, 2026, 2099] {
            let mut count = 0;
            for (on, what) in kept(date(year, 1, 1), date(year, 12, 31), site) {
                for p in pujas(on, what, site) {
                    count += 1;
                    let (from, to) = (site.midnight(on), site.midnight(on) + 2.0 * 86_400.0);
                    let end = p.end.unwrap_or(p.start + 1.0);
                    assert!(from <= p.start && p.start < end && end <= to, "{on} {p:?} at {}", site.lat);
                }
            }
            assert!(count > 40 || site.lat > 66.0, "{count} at {}", site.lat);
        }
    }
}
