//! Eclipses and their sutak against drikpanchang.com.

use nitya_panchang::eclipse::{Depth, Eclipse, eclipses};
use nitya_panchang::panchang::{Kept, Site, kept};
use jiff::civil::{Date, date};
use jiff::tz::TimeZone;

fn site(lat: f64, lon: f64, tz: &str) -> Site {
    Site { lat, lon, tz: TimeZone::get(tz).unwrap() }
}

fn delhi() -> Site {
    site(28.6358, 77.2244, "Asia/Kolkata")
}

fn new_york() -> Site {
    site(40.7142, -74.0058, "America/New_York")
}

fn london() -> Site {
    site(51.5083, -0.1256, "Europe/London")
}

fn of(from: Date, to: Date, site: &Site) -> Vec<Eclipse> {
    eclipses(site.midnight(from), site.midnight(to), site)
}

/// Minutes from midnight of `on`.
fn minutes(t: f64, on: Date, site: &Site) -> f64 {
    (t - site.midnight(on)) / 60.0
}

/// Begins, ends, sutak, short sutak, as hours and minutes; past 24 is the
/// next day and below 0 the one before.
type Times = [(i32, i32); 4];

#[test]
fn agrees_with_drikpanchang() {
    let all: [(Site, Date, bool, Depth, Times); 5] = [
        (delhi(), date(2025, 9, 7), true, Depth::Total, [(21, 58), (25, 26), (12, 19), (18, 36)]),
        // Begins with moonrise, when the total part is over.
        (delhi(), date(2026, 3, 3), true, Depth::Partial, [(18, 26), (18, 46), (9, 39), (15, 28)]),
        // Ends with moonset; sutak from 5:49 PM the evening before.
        (new_york(), date(2026, 3, 3), true, Depth::Total, [(4, 51), (6, 24), (-7, 49), (0, 8)]),
        (new_york(), date(2026, 8, 27), true, Depth::Partial, [(22, 34), (25, 51), (12, 57), (19, 36)]),
        (london(), date(2026, 8, 12), false, Depth::Partial, [(18, 17), (20, 6), (3, 24), (13, 5)]),
    ];
    for (site, on, moon, depth, times) in all {
        let near = jiff::Span::new().days(3);
        let found = of(on.saturating_sub(near), on.saturating_add(near), &site);
        assert_eq!(found.len(), 1, "{on}");
        let e = found[0];
        let s = e.seen.unwrap();
        assert_eq!((e.moon, s.depth, e.date(&site)), (moon, depth, on));
        for (ours, (h, m)) in [s.slot.start, s.slot.end, s.sutak, s.short_sutak].into_iter().zip(times) {
            let off = minutes(ours, on, &site) - f64::from(h * 60 + m);
            println!("{on} {h}:{m:02} off by {off:.1} min");
            assert!((-1.6..2.6).contains(&off), "{on} {h}:{m:02}: {off:.1}");
        }
    }
}

#[test]
fn says_what_cannot_be_seen() {
    let year = |y: i16, site: &Site| of(date(y, 1, 1), date(y + 1, 1, 1), site);
    let list = |y, site: &Site| year(y, site).iter().map(|e| (e.moon, e.seen.is_some())).collect::<Vec<_>>();
    // Feb 17, Mar 3, Aug 12, Aug 28.
    assert_eq!(list(2026, &delhi()), [(false, false), (true, true), (false, false), (true, false)]);
    // Only of the Sun in 2027: those of the Moon are in the outer shadow.
    let found = year(2027, &delhi());
    assert!(found.len() == 2 && found.iter().all(|e| !e.moon));
    assert!(found[0].seen.is_none());
    // Delhi sees the end of the day of August 2, 2027.
    let last = found[1].seen.unwrap();
    assert_eq!((found[1].date(&delhi()), last.depth), (date(2027, 8, 2), Depth::Partial));
    assert!(last.slot.end <= delhi().sun(date(2027, 8, 2)).set + 1.0);
    // Luxor is in the middle of the path.
    let luxor = year(2027, &site(25.7, 32.64, "Africa/Cairo"))[1].seen.unwrap();
    assert_eq!(luxor.depth, Depth::Total);
}

#[test]
fn only_what_is_seen_is_kept() {
    let of = |site: &Site| {
        let all = kept(date(2026, 1, 1), date(2026, 12, 31), site);
        all.into_iter().filter(|(_, k)| matches!(k, Kept::Eclipse(_))).map(|(d, _)| d).collect::<Vec<_>>()
    };
    assert_eq!(of(&delhi()), [date(2026, 3, 3)]);
    assert_eq!(of(&new_york())[..1], [date(2026, 3, 3)]);
    assert!(of(&new_york()).contains(&date(2026, 8, 27)));
}

/// Every year and far places: nothing fails, and all is in order.
#[test]
fn holds_everywhere() {
    let sites = [delhi(), site(78.2, 15.6, "Arctic/Longyearbyen"), site(-36.8, 174.7, "Pacific/Auckland")];
    std::thread::scope(|scope| {
        for site in &sites {
            scope.spawn(move || {
                let begin = std::time::Instant::now();
                let all = of(date(1899, 12, 30), date(2101, 1, 2), site);
                println!("{} eclipses, {} seen, {:?}", all.len(), all.iter().filter(|e| e.seen.is_some()).count(), begin.elapsed());
                assert!(all.len() > 700);
                for e in all {
                    let Some(s) = e.seen else { continue };
                    let long = s.slot.end - s.slot.start;
                    assert!(s.sutak < s.short_sutak && s.short_sutak < s.slot.start, "{e:?}");
                    assert!(long > 0.0 && long < 4.2 * 3600.0, "{e:?}");
                    assert!(s.slot.start - s.sutak < 24.0 * 3600.0, "{e:?}");
                    assert!(s.peak.is_none_or(|p| s.slot.holds(p)));
                }
            });
        }
    });
}
