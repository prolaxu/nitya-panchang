//! The places of the grahas.

use jiff::civil::date;
use nitya_panchang::astro::{grahas, lagna, lagna_starts};
use nitya_panchang::panchang::Site;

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

/// The lagnas of Kathmandu in a printed patro, to three minutes: 14 and 28
/// April 2027, from Mesha on, in hours of the first day.
#[test]
fn lagnas_agree_with_a_patro() {
    let site = Site { lat: 27.7, lon: 85.32, tz: jiff::tz::TimeZone::get("Asia/Kathmandu").unwrap() };
    let days = [
        (14, "5:46 7:22 9:18 11:33 13:52 16:08 18:24 20:42 23:00 25:04 26:47 28:16"),
        (28, "28:47 6:27 8:23 10:37 12:57 15:13 17:29 19:47 22:05 24:09 25:52 27:21"),
    ];
    for (day, theirs) in days {
        let on = date(2027, 4, day);
        let ours = lagna_starts(site.lat, site.lon, site.sun(on).rise).unwrap();
        for (sign, (t, there)) in ours.iter().zip(theirs.split(' ')).enumerate() {
            let (h, m) = there.split_once(':').unwrap();
            let there = site.midnight(on) + h.parse::<f64>().unwrap() * 3600.0 + m.parse::<f64>().unwrap() * 60.0;
            assert!((t - there).abs() < 180.0, "{on} {sign}: {:.1} minutes off", (t - there) / 60.0);
        }
    }
}

/// Each sign begins to rise once in a day, wherever lagnas go round.
#[test]
fn every_lagna_has_its_time() {
    let from = 1_798_050_600.0;
    for lat in [-59.0, -33.9, 0.0, 28.6, 51.5, 59.9] {
        for day in 0..12 {
            let t = from + f64::from(day) * 30.0 * 86_400.0;
            let starts = lagna_starts(lat, 77.2, t).unwrap();
            for (sign, start) in starts.iter().enumerate() {
                assert!(*start > t && *start < t + 87_300.0, "{lat} {sign}");
                let there = lagna(lat, 77.2, start + 2.0).unwrap();
                assert_eq!((there / 30.0) as usize, sign, "{lat}: {there}");
            }
        }
    }
    assert!(lagna_starts(69.6, 18.9, from).is_none() && lagna(69.6, 18.9, from).is_none());
}
