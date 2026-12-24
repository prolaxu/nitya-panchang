//! The numbers, against other people's.

use nitya_panchang::lang::Lang;
use nitya_panchang::panchang::{Day, Kept, MAX_YEAR, MIN_YEAR, Site, kept};
use nitya_panchang::places::Place;
use jiff::civil::{Date, date};

fn site(name: &str) -> Site {
    let world = crate::places::world();
    let found = (0..world.len()).map(|i| world.get(i)).find(|p| p.name == name);
    site_of(&found.unwrap())
}

fn site_of(p: &Place) -> Site {
    Site {
        lat: p.lat,
        lon: p.lon,
        tz: jiff::tz::TimeZone::get(&p.zone).unwrap(),
    }
}

#[test]
fn big_cities_have_noon_at_noon() {
    let world = crate::places::world();
    for c in (0..300).map(|i| world.get(i)) {
        let day = Day::new(date(2026, 3, 21), &site_of(&c));
        assert!(day.sun.real, "{}", c.name);
        let noon = site_of(&c).local((day.sun.rise + day.sun.set) / 2.0).hour();
        assert!((11..=15).contains(&noon), "{}: noon at {noon}", c.name);
    }
}

/// How far we are from the published numbers, in seconds: sunrise, sunset, and
/// the ends of the tithi, nakshatra and yoga.
#[derive(Default)]
struct Difference {
    days: usize,
    wrong: usize,
    worst: [f64; 5],
    sum: [f64; 5],
}

fn compare(lines: &[&str]) -> Difference {
    let ktm = site("Kathmandu");
    let mut all = Difference::default();
    for line in lines {
        let f: Vec<&str> = line.split(',').collect();
        let when: Date = f[0].parse().unwrap();
        let day = Day::new(when, &ktm);
        let midnight = ktm.midnight(when);
        let mut check = |i: usize, ours: f64, theirs: &str| {
            let off = (ours - midnight - theirs.parse::<f64>().unwrap()).abs();
            all.worst[i] = all.worst[i].max(off);
            all.sum[i] += off;
        };
        check(0, day.sun.rise, f[1]);
        check(1, day.sun.set, f[2]);
        for (i, limb) in [&day.tithi, &day.nakshatra, &day.yoga].into_iter().enumerate() {
            // One that ends within minutes of sunrise may fall either side.
            match limb.iter().find(|s| s.index.to_string() == f[3 + 2 * i]) {
                Some(s) => check(2 + i, s.end, f[4 + 2 * i]),
                None => {
                    all.wrong += 1;
                    println!("{line}: {:?}", limb[0]);
                }
            }
        }
        all.days += 1;
    }
    all
}

/// `PANCHANG_CSV` checks another file, laid out the same.
#[test]
fn limbs_match_a_published_panchang() {
    let file = std::env::var("PANCHANG_CSV").unwrap_or("tests/data/kathmandu.csv".into());
    let text = std::fs::read_to_string(file).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
    let mut all = Difference::default();
    std::thread::scope(|s| {
        let parts: Vec<_> = lines
            .chunks(lines.len().div_ceil(4))
            .map(|part| s.spawn(|| compare(part)))
            .collect();
        for part in parts {
            let part = part.join().unwrap();
            all.days += part.days;
            all.wrong += part.wrong;
            for i in 0..5 {
                all.worst[i] = all.worst[i].max(part.worst[i]);
                all.sum[i] += part.sum[i];
            }
        }
    });
    let mean = all.sum.map(|s| s / all.days as f64);
    println!("{} days, {} wrong; worst {:?} s, mean {mean:?} s", all.days, all.wrong, all.worst);
    assert!(all.wrong * 200 < all.days, "{} of {} wrong", all.wrong, all.days);
}

/// Every time on drikpanchang.com's page of a day, read on 2026-12-24.
#[test]
fn days_match_drikpanchang() {
    // Sunrise, sunset, moonrise, moonset; the ends of tithi, nakshatra, yoga
    // and karana; the starts and ends of Brahma, Abhijit, Rahu, Yamaganda and
    // Gulika. In minutes after midnight; a day more is 1440.
    let at = |h: i32, m: i32| h * 60 + m;
    let delhi = [
        at(7, 11), at(17, 30), at(17, 52), at(7, 22), at(27, 7), at(25, 47), at(12, 51), at(17, 1),
        at(5, 22), at(6, 16), at(12, 0), at(12, 41), at(13, 38), at(14, 56), at(7, 11), at(8, 28),
        at(9, 46), at(11, 3),
    ];
    // Shatabhisha lasts past the next sunrise there, so no end is shown.
    let new_york = [
        at(5, 30), at(20, 30), at(23, 19), at(9, 49), at(28, 0), 0, at(7, 32), at(15, 39),
        at(4, 18), at(4, 54), at(12, 30), at(13, 30), at(9, 15), at(11, 8), at(14, 53), at(16, 45),
        at(5, 30), at(7, 23),
    ];
    for (city, on, theirs) in [
        ("New Delhi", date(2026, 12, 24), delhi),
        ("New York City", date(2026, 7, 4), new_york),
    ] {
        let site = site(city);
        let day = Day::new(on, &site);
        let abhijit = day.abhijit.unwrap();
        let ours = [
            day.sun.rise, day.sun.set, day.moonrise.unwrap(), day.moonset.unwrap(),
            day.tithi[0].end, day.nakshatra[0].end, day.yoga[0].end, day.karana[0].end,
            day.brahma.start, day.brahma.end, abhijit.start, abhijit.end, day.rahu.start,
            day.rahu.end, day.yamaganda.start, day.yamaganda.end, day.gulika.start, day.gulika.end,
        ];
        for (i, (ours, theirs)) in ours.iter().zip(theirs).enumerate() {
            let ours = (ours - site.midnight(on)) / 60.0;
            let off = ours - f64::from(theirs);
            assert!(theirs == 0 || off.abs() < 2.0, "{city}, time {i}: {off:.1} minutes off");
        }
        assert_eq!(day.vikram, 2083);
    }
}

fn all_kept(year: i16, city: &str) -> Vec<(String, &'static str)> {
    let en = Lang::new("en");
    kept(date(year, 1, 1), date(year, 12, 31), &site(city))
        .into_iter()
        .filter_map(|(d, k)| match k {
            Kept::Festival(f) => Some((d.to_string(), en.name("festivals", f))),
            Kept::Ekadashi(n) => Some((d.to_string(), en.name("ekadashis", n))),
            Kept::Sankranti(9) => Some((d.to_string(), "Makar Sankranti")),
            _ => None,
        })
        .collect()
}

/// drikpanchang.com's calendars of 2026 and 2027 for New Delhi, read on
/// 2026-12-24. Where it gives an Ekadashi two days, the first.
#[test]
fn festivals_match_drikpanchang() {
    let mut off = Vec::new();
    for year in [2026, 2027] {
        let ours = all_kept(year, "New Delhi");
        let text = std::fs::read_to_string("tests/data/festivals.txt").unwrap();
        for line in text.lines().filter(|l| l.starts_with(&year.to_string())) {
            let (on, name) = line.split_once(' ').unwrap();
            if !ours.iter().any(|(d, n)| d == on && *n == name) {
                let days = ours.iter().filter(|(_, n)| *n == name).map(|(d, _)| d.as_str());
                off.push(format!("{line}, not {:?}", days.collect::<Vec<_>>()));
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

/// Polar day, polar night, and both ends of the range.
#[test]
fn far_places_and_years_work() {
    let north = Site { lat: 78.22, lon: 15.65, ..site("Oslo") };
    assert!(!Day::new(date(2026, 6, 21), &north).sun.real);
    assert!(!Day::new(date(2026, 12, 21), &north).sun.real);
    kept(date(2026, 1, 1), date(2026, 12, 31), &north);
    for year in [MIN_YEAR, MAX_YEAR] {
        assert!(!all_kept(year, "New Delhi").is_empty());
    }
}

/// Its rule depends on a nakshatra too, so more years of it.
#[test]
fn janmashtami_follows_rohini() {
    for (year, on) in [(2024, "2024-08-26"), (2025, "2025-08-15"), (2027, "2027-08-25")] {
        let days = all_kept(year, "New Delhi");
        let ours = days.iter().find(|(_, n)| *n == "Krishna Janmashtami").unwrap();
        assert_eq!(ours.0, on);
    }
}
