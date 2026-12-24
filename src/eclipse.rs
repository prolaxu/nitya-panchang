//! Grahan: the eclipses of the Sun and Moon, what a place sees of them, and
//! their sutak. Those of the Moon that only the pale outer shadow makes can't
//! be seen by eye and aren't kept, so they are left out.

use crate::astro::{self, DAY};
use crate::panchang::{Site, Slot};
use jiff::civil::Date;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Depth {
    Partial,
    Total,
    /// The Moon leaves a ring of the Sun.
    Annular,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Eclipse {
    /// Of the Moon, not the Sun.
    pub moon: bool,
    /// When it is deepest on the whole Earth.
    pub greatest: f64,
    /// None if it can't be seen from the place; then nothing is kept.
    pub seen: Option<Seen>,
}

/// What a place sees, while the Sun or Moon is up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Seen {
    pub slot: Slot,
    /// The deepest it gets there.
    pub depth: Depth,
    /// None if that is while it is down.
    pub peak: Option<f64>,
    /// When sutak begins; it ends with the eclipse.
    pub sutak: f64,
    /// The same for children, the old and the sick.
    pub short_sutak: f64,
}

impl Eclipse {
    /// The day it is counted to: that on which it is first seen there.
    pub fn date(&self, site: &Site) -> Date {
        site.local(self.seen.map_or(self.greatest, |s| s.slot.start)).date()
    }

    /// From the beginning of sutak to the end.
    pub fn kept(&self) -> Option<Slot> {
        self.seen.map(|s| Slot { start: s.sutak, end: s.slot.end })
    }
}

/// The eclipses whose greatest moment is between `from` and `to`, in order.
pub fn eclipses(from: f64, to: f64, site: &Site) -> Vec<Eclipse> {
    let mut found: Vec<Eclipse> = astro::shadows(from, to, site.lat, site.lon)
        .into_iter()
        .map(|s| Eclipse {
            moon: s.moon,
            greatest: s.greatest,
            seen: s.partial.and_then(|p| seen(&s, p, site)),
        })
        .collect();
    found.sort_by(|a, b| a.greatest.total_cmp(&b.greatest));
    found
}

fn seen(shadow: &astro::Shadow, (start, end): (f64, f64), site: &Site) -> Option<Seen> {
    let (start, end) = astro::while_up(shadow.moon, start, end, site.lat, site.lon)?;
    let slot = Slot { start, end };
    let deep = shadow.deep.is_some_and(|(a, b)| a < end && start < b);
    let (sutak, short_sutak) = sutak(shadow.moon, start, site);
    Some(Seen {
        slot,
        depth: match (deep, shadow.ring) {
            (false, _) => Depth::Partial,
            (true, false) => Depth::Total,
            (true, true) => Depth::Annular,
        },
        peak: slot.holds(shadow.peak).then_some(shadow.peak),
        sutak,
        short_sutak,
    })
}

/// Day and night have four praharas each. Sutak begins four of them before
/// the one in which an eclipse of the Sun is first seen, and three before
/// that of the Moon; the short one begins one before.
fn sutak(moon: bool, start: f64, site: &Site) -> (f64, f64) {
    let date = site.local(start).date();
    let suns: Vec<_> = (-2..=2).map(|n| site.sun(date.saturating_add(jiff::Span::new().days(n)))).collect();
    let mut praharas = Vec::new();
    for pair in suns.windows(2) {
        let (rise, set, next) = (pair[0].rise, pair[0].set, pair[1].rise);
        praharas.extend((0..4).map(|i| rise + (set - rise) * f64::from(i) / 4.0));
        praharas.extend((0..4).map(|i| set + (next - set) * f64::from(i) / 4.0));
    }
    let now = praharas.partition_point(|p| *p <= start).saturating_sub(1);
    let before = |n: usize| praharas.get(now.saturating_sub(n)).copied().unwrap_or(start - DAY / 2.0);
    (before(if moon { 3 } else { 4 }), before(1))
}
