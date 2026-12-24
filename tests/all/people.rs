//! Family dates by tithi, and the places of the grahas.

use nitya_panchang::astro::grahas;
use nitya_panchang::panchang::Site;
use nitya_panchang::people::{Kind, Person, date as read_date, parse, text, time as read_time};
use jiff::civil::{Date, date, time};

fn delhi() -> Site {
    Site { lat: 28.6358, lon: 77.2245, tz: jiff::tz::TimeZone::get("Asia/Kolkata").unwrap() }
}

fn person(kind: Kind, on: Date) -> Person {
    Person {
        name: "A".into(),
        kind,
        date: on,
        time: time(12, 0, 0, 0),
        place: "New Delhi".into(),
        lat: 28.6358,
        lon: 77.2245,
        zone: "Asia/Kolkata".into(),
    }
}

/// Born on a festival, the birthday is always on that festival.
#[test]
fn birthdays_follow_the_tithi() {
    // Ram Navami 2025 at noon; Buddha Purnima 2020.
    let p = person(Kind::Birthday, date(2025, 4, 6));
    assert_eq!(p.lunar().1, 8);
    assert_eq!(p.next(date(2026, 1, 1), &delhi()), Some(date(2026, 3, 27)));
    let p = person(Kind::Birthday, date(2020, 5, 7));
    // 2026 has two months of Jyeshtha, so Vaishakha's full moon is on 1 May.
    assert_eq!(p.next(date(2026, 1, 1), &delhi()), Some(date(2026, 5, 1)));
    // The day itself counts, the day after it means next year.
    assert_eq!(p.next(date(2026, 5, 1), &delhi()), Some(date(2026, 5, 1)));
    assert_eq!(p.next(date(2026, 5, 2), &delhi()), Some(date(2027, 5, 20)));
}

#[test]
fn born_in_an_extra_month_is_kept_in_the_usual_one() {
    let p = person(Kind::Birthday, date(2026, 6, 1));
    assert!(p.lunar().0.adhika);
    let next = p.next(date(2027, 1, 1), &delhi()).unwrap();
    assert!((date(2027, 6, 4)..=date(2027, 7, 4)).contains(&next), "{next}");
}

/// Everybody has a day every year, whatever the date and place.
#[test]
fn there_is_always_a_next_one() {
    let mut on = date(1951, 1, 3);
    while on < date(2020, 1, 1) {
        for kind in [Kind::Birthday, Kind::Shraddha] {
            let next = person(kind, on).next(date(2026, 12, 24), &delhi()).unwrap();
            let days = (next - date(2026, 12, 24)).get_days();
            assert!((0..=386).contains(&days), "{on} {next}");
        }
        on = on.saturating_add(jiff::Span::new().days(211));
    }
}

#[test]
fn reads_what_people_type() {
    for text in ["24 12 1990", "24/12/1990", "1990-12-24", " 24.12.1990 "] {
        assert_eq!(read_date(text), Some(date(1990, 12, 24)), "{text}");
    }
    for text in ["", "24 12", "31 2 1990", "1 1 1700", "a", "1 2 3 4", "24 12 90"] {
        assert_eq!(read_date(text), None, "{text}");
    }
    for (text, h, m) in [("14:30", 14, 30), ("2:30 pm", 14, 30), ("12.05 AM", 0, 5), ("9", 9, 0), ("7 15", 7, 15)] {
        assert_eq!(read_time(text), Some(time(h, m, 0, 0)), "{text}");
    }
    for text in ["", "25:00", "13 pm", "noon", "1:2:3"] {
        assert_eq!(read_time(text), None, "{text}");
    }
}

#[test]
fn the_file_keeps_everyone_and_skips_damage() {
    let mut a = person(Kind::Shraddha, date(1990, 12, 24));
    a.name = "Mā\tta\n= |".into();
    let b = person(Kind::Anniversary, date(2001, 2, 3));
    let file = text(&[a.clone(), b.clone()]);
    a.name = "Mā ta = |".into();
    assert_eq!(parse(&format!("{file}broken line\nX\t9\t2000-01-01\t01:00\tY\t1\t1\tUTC\n")), [a, b]);
}

/// drikpanchang.com, New Delhi, 24 December 2026 at noon.
#[test]
fn the_grahas_agree() {
    let t = 1_798_093_800.0;
    let all = grahas(t);
    for (i, there) in [248.2, 71.21, 134.43, 243.41, 122.57, 201.76, 343.85].into_iter().enumerate() {
        assert!((all[i].longitude - there).abs() < 0.02, "{i}: {} {there}", all[i].longitude);
    }
    let retrograde: Vec<usize> = (0..7).filter(|i| all[*i].retrograde).collect();
    assert_eq!(retrograde, [4]);
    let apart = (all[7].longitude - all[8].longitude).abs();
    assert!((apart - 180.0).abs() < 1e-9);
}

/// onlinejyotish.com's Lahiri table for 2026 at 0:00 GMT.
#[test]
fn degrees_agree_to_a_second_of_arc() {
    let new_year = 1_767_225_600.0;
    let table = [
        (0.0, [256.3467771, 42.4937893, 258.4663480, 244.4298095, 87.1357849]),
        (9.0, [265.5160018, 168.1554298, 265.3893145, 258.4046604, 85.9344263]),
        (19.0, [275.7028715, 289.2880604, 273.1401955, 274.6175770, 84.5997284]),
    ];
    for (days, theirs) in table {
        let ours = grahas(new_year + days * 86_400.0);
        for (i, (g, there)) in ours.iter().zip(theirs).enumerate() {
            let off = (g.longitude - there) * 3600.0;
            println!("day {days} graha {i}: {off:.2} seconds of arc");
            assert!(off.abs() < 1.5, "day {days} graha {i}: {off}");
        }
    }
}
