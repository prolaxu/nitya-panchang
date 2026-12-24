//! Good days for a wedding, a new home, a vehicle or property: "panchang
//! shuddhi", the rules about the calendar and the sky that hold for everyone.
//! The lagna and the horoscopes of the people are left to a priest.
//!
//! The rules are the classical ones, with the choices that drikpanchang.com
//! makes among them; `tests/data/muhurta.txt` has two years of its dates.

use crate::astro::{DAY, Limb, Span, Star, hidden};
use crate::eclipse::{Eclipse, eclipses};
use crate::panchang::{Month, Site, Slot};
use jiff::civil::Date;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Purpose {
    Marriage,
    GrihaPravesh,
    Vehicle,
    Property,
}

pub const PURPOSES: [Purpose; 4] = [Purpose::Marriage, Purpose::GrihaPravesh, Purpose::Vehicle, Purpose::Property];

/// Why whole weeks are closed, in the order of the list `closed_why`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Why {
    SunSign,
    Chaturmas,
    Adhika,
    Jupiter,
    Venus,
    Month,
    PitruPaksha,
}

/// A good day: from when to when, and what is in force then.
#[derive(Clone, PartialEq, Debug)]
pub struct Good {
    pub date: Date,
    pub slot: Slot,
    pub nakshatra: Vec<u32>,
    pub tithi: Vec<u32>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Found {
    pub good: Vec<Good>,
    /// First and last day.
    pub closed: Vec<(Date, Date, Why)>,
}

impl Purpose {
    fn nakshatras(self) -> &'static [u32] {
        match self {
            Purpose::Marriage => &[3, 4, 9, 11, 12, 14, 16, 18, 20, 25, 26],
            Purpose::GrihaPravesh => &[3, 4, 11, 13, 16, 20, 25, 26],
            Purpose::Vehicle => &[3, 4, 6, 7, 12, 13, 14, 16, 21, 22, 23, 26],
            Purpose::Property => &[4, 6, 8, 9, 10, 15, 16, 18, 19, 24, 26],
        }
    }

    /// 0 is Sunday.
    fn weekday(self, day: usize) -> bool {
        match self {
            Purpose::Marriage => true,
            Purpose::GrihaPravesh => !matches!(day, 0 | 2),
            Purpose::Vehicle => !matches!(day, 2 | 6),
            Purpose::Property => matches!(day, 4 | 5),
        }
    }

    /// Tithis to leave out.
    fn bad_tithi(self, n: u32) -> bool {
        match self {
            Purpose::Marriage | Purpose::Property => false,
            // The fourth, sixth, eighth, ninth, twelfth and fourteenth, the
            // new and full moon and the days beside them.
            Purpose::GrihaPravesh => {
                matches!(n, 0 | 3 | 5 | 7 | 8 | 11 | 13 | 14 | 18 | 20 | 22 | 23 | 26 | 27 | 28 | 29)
            }
            Purpose::Vehicle => {
                matches!(n, 0 | 1 | 3 | 6 | 8 | 11 | 13 | 16 | 18 | 21 | 23 | 26 | 28 | 29)
            }
        }
    }

    /// Why no day with this tithi of this month, or sign of the Sun, will do.
    fn closed(self, month: Month, tithi: u32, sun: u32) -> Option<Why> {
        let m = month.amanta;
        // From the eleventh of Ashadha to that of Kartika Vishnu sleeps.
        let asleep = matches!(m, 4..=6) || (m == 3 && tithi >= 10 && !month.adhika) || (m == 7 && tithi <= 10);
        match self {
            _ if month.adhika => Some(Why::Adhika),
            Purpose::Marriage if asleep => Some(Why::Chaturmas),
            Purpose::Marriage if matches!(sun, 3 | 4 | 5 | 8 | 11) => Some(Why::SunSign),
            Purpose::GrihaPravesh if matches!(m, 0 | 3 | 4 | 5 | 6 | 9) => Some(Why::Month),
            _ => None,
        }
    }

    fn needs_stars(self) -> bool {
        matches!(self, Purpose::Marriage | Purpose::GrihaPravesh)
    }
}

/// Yogas closed to weddings: Vishkambha, Atiganda, Shula, Ganda, Vyaghata,
/// Vajra, Vyatipata, Parigha and Vaidhriti.
const BAD_YOGAS: [u32; 9] = [0, 5, 8, 9, 12, 14, 16, 18, 26];

/// Vishti, or Bhadra, and the four that come once a month.
fn bad_karana(n: u32) -> bool {
    n == 0 || n > 56 || n % 7 == 0
}

/// Takes the time of `bad` out of every slot.
fn cut(slots: Vec<Slot>, bad: impl Iterator<Item = Slot>) -> Vec<Slot> {
    bad.fold(slots, |slots, b| {
        let around = |s: Slot| [Slot { start: s.start, end: s.end.min(b.start) }, Slot { start: s.start.max(b.end), end: s.end }];
        slots.into_iter().flat_map(around).filter(|s| s.end > s.start).collect()
    })
}

/// Shorter than this is no use to anyone.
const SHORTEST: f64 = 300.0;

/// A vehicle is bought by day: at the latest this long after sunset.
const TOO_LATE: f64 = 2.5 * 3600.0;

/// The good days from `from` to `to`, and the times that are closed.
pub fn find(purpose: Purpose, from: Date, to: Date, site: &Site) -> Found {
    let days = |n: i32| jiff::Span::new().days(n);
    let count = (to - from).get_days() + 1;
    let suns: Vec<_> = (0..=count).map(|i| site.sun(from.saturating_add(days(i)))).collect();
    let (start, end) = (suns[0].rise, suns[suns.len() - 1].rise);

    let tithis = Limb::Tithi.between(start, end);
    let mut month = Month::of(tithis[0]);
    let months: Vec<Month> = tithis
        .iter()
        .map(|t| {
            if t.index == 0 {
                month = Month::of(*t);
            }
            month
        })
        .collect();
    let signs = Limb::SunSign.between(start, end);
    let nakshatras = Limb::Nakshatra.between(start, end);
    let marriage = purpose == Purpose::Marriage;
    let (yogas, karanas) = if marriage {
        (Limb::Yoga.between(start, end), Limb::Karana.between(start, end))
    } else {
        (Vec::new(), Vec::new())
    };
    // Three days before a star goes and after it is back are closed too.
    let lost = |star: Star| -> Vec<bool> {
        if !purpose.needs_stars() {
            return vec![false; count as usize];
        }
        let hides = |i: i32| hidden(star, site.lat, site.lon, site.midnight(from.saturating_add(days(i))));
        let hides: Vec<bool> = (-3..count + 3).map(hides).collect();
        hides.windows(7).map(|w| w.contains(&true)).collect()
    };
    let (jupiter, venus) = (lost(Star::Jupiter), lost(Star::Venus));
    // Nothing is begun from the sutak of an eclipse until it is over.
    let shadows: Vec<Slot> = eclipses(start - DAY, end + 2.0 * DAY, site).iter().filter_map(Eclipse::kept).collect();

    let mut found = Found::default();
    for i in 0..count as usize {
        let date = from.saturating_add(days(i as i32));
        let day = Slot { start: suns[i].rise, end: suns[i + 1].rise };
        let during = |s: &Span| s.start < day.end && s.end > day.start;
        let today: Vec<(&Span, &Month)> = tithis.iter().zip(&months).filter(|(t, _)| during(t)).collect();
        let sign = |s: &Span| today.iter().find_map(|(t, m)| purpose.closed(**m, t.index, s.index));
        let first = today.first().map(|(t, m)| (t.index, m.amanta));
        let why = if venus[i] {
            Some(Why::Venus)
        } else if jupiter[i] {
            Some(Why::Jupiter)
        } else if purpose == Purpose::Vehicle && first.is_some_and(|(t, m)| t >= 15 && m == 5) {
            Some(Why::PitruPaksha)
        } else {
            signs.iter().filter(|s| during(s)).find_map(sign)
        };
        // On the day Vishnu wakes, by the tithi at sunrise, the rest is open.
        let asleep = |t: &Span, m: &Month| purpose.closed(*m, t.index, 0) == Some(Why::Chaturmas);
        let wakes = why == Some(Why::Chaturmas) && first.is_some_and(|(t, _)| t == 10) && today.last().is_some_and(|(t, m)| !asleep(t, m));
        if let Some(why) = why.filter(|_| !wakes) {
            match found.closed.last_mut() {
                Some((_, last, w)) if *w == why && last.saturating_add(days(1)) == date => *last = date,
                _ => found.closed.push((date, date, why)),
            }
            continue;
        }
        if !purpose.weekday(date.weekday().to_sunday_zero_offset() as usize) {
            continue;
        }
        let mut slots: Vec<Slot> = Vec::new();
        for n in nakshatras.iter().filter(|n| during(n) && purpose.nakshatras().contains(&n.index)) {
            // Weddings leave out the first quarter of Magha and Mula and the
            // last of Revati.
            let quarter = (n.end - n.start) / 4.0;
            let (skip, stop) = match n.index {
                9 | 18 if marriage => (quarter, 0.0),
                26 if marriage => (0.0, quarter),
                _ => (0.0, 0.0),
            };
            let slot = Slot { start: day.start.max(n.start + skip), end: day.end.min(n.end - stop) };
            match slots.last_mut() {
                Some(last) if slot.start - last.end < 1.0 => last.end = slot.end,
                _ if slot.end > slot.start => slots.push(slot),
                _ => {}
            }
        }
        let whole = |s: &Span| Slot { start: s.start, end: s.end };
        let slots = cut(slots, tithis.iter().filter(|t| during(t) && purpose.bad_tithi(t.index)).map(whole));
        let slots = cut(slots, yogas.iter().filter(|y| during(y) && BAD_YOGAS.contains(&y.index)).map(whole));
        let slots = cut(slots, karanas.iter().filter(|k| during(k) && bad_karana(k.index)).map(whole));
        let slots = cut(slots, today.iter().filter(|(t, m)| wakes && asleep(t, m)).map(|(t, _)| whole(t)));
        let slots = cut(slots, shadows.iter().filter(|s| s.start < day.end && s.end > day.start).copied());
        let late = |s: &Slot| purpose == Purpose::Vehicle && s.start > suns[i].set + TOO_LATE;
        let Some(slot) = slots.into_iter().find(|s| s.end - s.start >= SHORTEST && !late(s)) else {
            continue;
        };
        let within = |all: &[Span]| -> Vec<u32> {
            all.iter().filter(|s| s.start < slot.end - 60.0 && s.end > slot.start + 60.0).map(|s| s.index).collect()
        };
        found.good.push(Good { date, slot, nakshatra: within(&nakshatras), tithi: within(&tithis) });
    }
    found
}
