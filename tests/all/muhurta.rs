//! The muhurta rules against two years of drikpanchang.com's dates.

use nitya_panchang::muhurta::{PURPOSES, Purpose, Why, find};
use nitya_panchang::panchang::Site;
use jiff::civil::{Date, date};
use std::collections::BTreeMap;

fn delhi() -> Site {
    Site { lat: 28.6358, lon: 77.2245, tz: jiff::tz::TimeZone::get("Asia/Kolkata").unwrap() }
}

/// Prints every difference, and allows as many as there are today, all in
/// cases where their own dates don't follow one rule.
fn compare(purpose: Purpose, name: &str, days_off: usize, times_off: usize) {
    // Their list is theirs, so it isn't in the repository.
    let Ok(list) = std::fs::read_to_string("tests/data/muhurta.txt") else {
        eprintln!("tests/data/muhurta.txt is missing: {name} is not compared");
        return;
    };
    let mut theirs = BTreeMap::new();
    for line in list.lines().filter(|l| l.starts_with(name)) {
        let p: Vec<&str> = line.split(' ').collect();
        let when: Date = p[1].parse().unwrap();
        theirs.insert(when, (p[2].parse::<f64>().unwrap(), p[3].parse::<f64>().unwrap()));
    }
    let found = find(purpose, date(2026, 1, 1), date(2027, 12, 31), &delhi());
    let ours: BTreeMap<Date, (f64, f64)> = found.good.iter().map(|g| (g.date, (g.slot.start, g.slot.end))).collect();
    let extra: Vec<_> = ours.keys().filter(|d| !theirs.contains_key(d)).collect();
    let missing: Vec<_> = theirs.keys().filter(|d| !ours.contains_key(d)).collect();
    let far = |(a, b): (f64, f64), (c, d): (f64, f64)| (a - c).abs() > 150.0 || (b - d).abs() > 150.0;
    let other: Vec<_> = theirs.iter().filter(|(d, t)| ours.get(d).is_some_and(|o| far(*o, **t))).map(|(d, _)| d).collect();
    println!("{name}: {} of theirs, extra {extra:?}, missing {missing:?}, other times {other:?}", theirs.len());
    assert!(extra.len() + missing.len() <= days_off && other.len() <= times_off);
}

#[test]
fn marriage_dates() {
    compare(Purpose::Marriage, "marriage", 4, 3);
}

#[test]
fn griha_pravesh_dates() {
    compare(Purpose::GrihaPravesh, "griha", 0, 1);
}

#[test]
fn vehicle_dates() {
    compare(Purpose::Vehicle, "vehicle", 6, 2);
}

#[test]
fn property_dates() {
    compare(Purpose::Property, "property", 0, 6);
}

#[test]
fn tells_why_months_are_closed() {
    let found = find(Purpose::Marriage, date(2026, 12, 1), date(2027, 2, 28), &delhi());
    assert_eq!(found.closed, [(date(2026, 12, 16), date(2027, 1, 14), Why::SunSign)]);
}

/// Near the poles, on the other side of the world and at the ends of the
/// calendar it still answers.
#[test]
fn works_everywhere() {
    for (lat, lon, zone) in [(69.65, 18.96, "Europe/Oslo"), (-45.0, 170.5, "Pacific/Auckland"), (40.7, -74.0, "America/New_York")] {
        let site = Site { lat, lon, tz: jiff::tz::TimeZone::get(zone).unwrap() };
        for (purpose, year) in PURPOSES.into_iter().zip([1900, 2026, 2027, 2100]) {
            find(purpose, date(year, 10, 1), date(year, 12, 31), &site);
        }
    }
}
