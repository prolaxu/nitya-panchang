//! The panchang of one day at one place: the five limbs, the good and bad
//! times, the lunar month, and the festivals. Times are Unix seconds.

use crate::astro::{Limb, Span, rise_set};
use crate::eclipse::{Eclipse, eclipses};
use crate::names::FESTIVALS;
use jiff::civil::Date;
use jiff::tz::TimeZone;

/// The ephemeris reaches a little further on both sides.
pub const MIN_YEAR: i16 = 1900;
pub const MAX_YEAR: i16 = 2100;

/// A place on the Earth and its clock.
#[derive(Clone, PartialEq, Debug)]
pub struct Site {
    pub lat: f64,
    pub lon: f64,
    pub tz: TimeZone,
}

impl Site {
    /// When `date` begins on the clocks there.
    pub fn midnight(&self, date: Date) -> f64 {
        date.to_zoned_datetime(self.tz.clone()).map_or(0.0, |z| z.timestamp().as_second() as f64)
    }

    /// The date and time on the clocks there.
    pub fn local(&self, t: f64) -> jiff::ZonedDateTime {
        let stamp = jiff::Timestamp::from_second(t.floor() as i64).unwrap_or_default();
        stamp.to_zoned_datetime(self.tz.clone())
    }

    pub fn sun(&self, date: Date) -> Sun {
        let midnight = self.midnight(date);
        let up = rise_set(false, true, self.lat, self.lon, midnight);
        let down = rise_set(false, false, self.lat, self.lon, up.unwrap_or(midnight));
        match (up, down) {
            (Some(rise), Some(set)) => Sun { rise, set, real: true },
            // Polar day or night: a panchang still needs a day, so 6 to 6.
            _ => Sun {
                rise: midnight + 6.0 * 3600.0,
                set: midnight + 18.0 * 3600.0,
                real: false,
            },
        }
    }
}

/// Sunrise and sunset; `real` is false where the Sun does neither that day.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sun {
    pub rise: f64,
    pub set: f64,
    pub real: bool,
}

/// A piece of time between two moments.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Slot {
    pub start: f64,
    pub end: f64,
}

impl Slot {
    /// Piece `n` of `of` equal ones between two moments.
    fn part(start: f64, end: f64, n: f64, of: f64) -> Slot {
        let size = (end - start) / of;
        Slot {
            start: start + n * size,
            end: start + (n + 1.0) * size,
        }
    }

    pub fn holds(&self, t: f64) -> bool {
        self.start <= t && t < self.end
    }
}

/// The eight parts of a day or night. The order is that of the day.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choghadiya {
    Udveg,
    Char,
    Labh,
    Amrit,
    Kaal,
    Shubh,
    Rog,
}

impl Choghadiya {
    const DAY: [Choghadiya; 7] = {
        use Choghadiya::*;
        [Udveg, Char, Labh, Amrit, Kaal, Shubh, Rog]
    };
    const NIGHT: [Choghadiya; 7] = {
        use Choghadiya::*;
        [Shubh, Amrit, Char, Rog, Kaal, Labh, Udveg]
    };

    /// 1 good, 0 fine for travel and everyday work, -1 to avoid.
    pub fn worth(self) -> i32 {
        match self {
            Choghadiya::Amrit | Choghadiya::Shubh | Choghadiya::Labh => 1,
            Choghadiya::Char => 0,
            _ => -1,
        }
    }
}

/// The lunar month, counted from new moon to new moon; 0 is Chaitra.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Month {
    pub amanta: u32,
    pub adhika: bool,
}

impl Month {
    /// The month that `tithi`, a tithi's span, is in.
    pub fn of(tithi: Span) -> Month {
        // From inside the tithi, so that rounding can't put it next door.
        let middle = (tithi.start + tithi.end) / 2.0;
        let age = Limb::Tithi.angle(middle) / 360.0 * 29.530_6;
        let new_moon = Limb::Tithi.when(0.0, middle - age * 86_400.0);
        let next = Limb::Tithi.when(0.0, new_moon + 29.530_6 * 86_400.0);
        let (sign, then) = (Limb::SunSign.at(new_moon), Limb::SunSign.at(next));
        Month {
            amanta: (sign + 1) % 12,
            adhika: sign == then,
        }
    }

    /// Its name where months end at the full moon, as in north India: the
    /// dark half already belongs to the next month.
    pub fn purnimanta(self, tithi: u32) -> u32 {
        if tithi >= 15 && !self.adhika { (self.amanta + 1) % 12 } else { self.amanta }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Day {
    pub date: Date,
    /// 0 is Sunday.
    pub weekday: usize,
    pub sun: Sun,
    pub next_rise: f64,
    pub moonrise: Option<f64>,
    pub moonset: Option<f64>,
    /// All in force between this sunrise and the next.
    pub tithi: Vec<Span>,
    pub nakshatra: Vec<Span>,
    pub yoga: Vec<Span>,
    pub karana: Vec<Span>,
    pub moon_sign: Vec<Span>,
    pub sun_sign: u32,
    pub month: Month,
    /// Vikram Samvat; the Shaka year is 135 less.
    pub vikram: i32,
    pub brahma: Slot,
    /// None on Wednesdays, when it isn't used.
    pub abhijit: Option<Slot>,
    pub rahu: Slot,
    pub yamaganda: Slot,
    pub gulika: Slot,
    pub day_parts: Vec<(Choghadiya, Slot)>,
    pub night_parts: Vec<(Choghadiya, Slot)>,
}

impl Day {
    pub fn new(date: Date, site: &Site) -> Day {
        let sun = site.sun(date);
        let next_rise = site.sun(date.saturating_add(jiff::Span::new().days(1))).rise;
        let last_set = site.sun(date.saturating_sub(jiff::Span::new().days(1))).set;
        let weekday = date.weekday().to_sunday_zero_offset() as usize;
        let midnight = site.midnight(date);
        let eighth = |n: [i32; 7]| eighth(date, sun, n);
        let all = |limb: Limb| limb.between(sun.rise, next_rise);
        let parts = |order: [Choghadiya; 7], first: Choghadiya, start: f64, end: f64| {
            let skip = order.iter().position(|c| *c == first).unwrap_or(0);
            (0..8)
                .map(|i| (order[(skip + i) % 7], Slot::part(start, end, i as f64, 8.0)))
                .collect::<Vec<_>>()
        };
        use Choghadiya::*;
        let by_day = [Udveg, Amrit, Rog, Labh, Shubh, Char, Kaal][weekday];
        let by_night = [Shubh, Char, Kaal, Udveg, Amrit, Rog, Labh][weekday];
        let tithi = all(Limb::Tithi);
        let month = Month::of(tithi[0]);
        // The year changes with Chaitra, in March or April.
        let begun = match date.month() {
            1 | 2 => false,
            3 | 4 => month.amanta < 9,
            _ => true,
        };
        Day {
            date,
            weekday,
            sun,
            next_rise,
            moonrise: rise_set(true, true, site.lat, site.lon, midnight),
            moonset: rise_set(true, false, site.lat, site.lon, midnight),
            nakshatra: all(Limb::Nakshatra),
            yoga: all(Limb::Yoga),
            karana: all(Limb::Karana),
            moon_sign: all(Limb::MoonSign),
            sun_sign: Limb::SunSign.at(sun.rise),
            month,
            vikram: i32::from(date.year()) + if begun { 57 } else { 56 },
            // The last but one of the night's 15 muhurtas, and the middle
            // one of the day's.
            brahma: Slot::part(last_set, sun.rise, 13.0, 15.0),
            abhijit: (weekday != 3).then(|| Slot::part(sun.rise, sun.set, 7.0, 15.0)),
            rahu: rahu_kaal(date, sun),
            yamaganda: eighth([5, 4, 3, 2, 1, 7, 6]),
            gulika: eighth([7, 6, 5, 4, 3, 2, 1]),
            day_parts: parts(Choghadiya::DAY, by_day, sun.rise, sun.set),
            night_parts: parts(Choghadiya::NIGHT, by_night, sun.set, next_rise),
            tithi,
        }
    }
}

/// The part of the day out of eight, by the weekday from Sunday.
fn eighth(date: Date, sun: Sun, n: [i32; 7]) -> Slot {
    let weekday = date.weekday().to_sunday_zero_offset() as usize;
    Slot::part(sun.rise, sun.set, f64::from(n[weekday] - 1), 8.0)
}

pub fn rahu_kaal(date: Date, sun: Sun) -> Slot {
    eighth(date, sun, [8, 2, 7, 5, 6, 4, 3])
}

/// The moment of the day at which a festival's tithi has to be in force.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kala {
    Sunrise,
    /// A fast that is broken after the next sunrise, before the twelfth tithi
    /// ends.
    Ekadashi,
    /// A fifth of the day in; a tithi over by then keeps to the day before.
    Morning,
    Midday,
    /// The fourth of the five parts of the day.
    Afternoon,
    /// Just after sunset.
    Dusk,
    Midnight,
    Moonrise,
    /// Midnight, or the next one if only that has Rohini, Krishna's
    /// nakshatra, and the tithi reaches that day.
    Janmashtami,
    /// Holika Dahan: at dusk, but not while Bhadra lasts past midnight if
    /// the full moon reaches well into the next day.
    Holika,
}

impl Kala {
    fn moment(self, date: Date, site: &Site) -> f64 {
        let sun = site.sun(date);
        let day = sun.set - sun.rise;
        match self {
            Kala::Sunrise | Kala::Ekadashi => sun.rise,
            Kala::Morning => sun.rise + day * 0.2,
            Kala::Midday => sun.rise + day * 0.5,
            Kala::Afternoon => sun.rise + day * 0.7,
            // A quarter of an hour in, so a tithi that ends with the day
            // doesn't count.
            Kala::Dusk | Kala::Holika => sun.set + 900.0,
            Kala::Midnight | Kala::Janmashtami => sun.set + (86_400.0 - day) * 0.5,
            Kala::Moonrise => rise_set(true, true, site.lat, site.lon, sun.rise).unwrap_or(sun.set),
        }
    }

    /// The day on which `tithi` is kept: the first whose moment comes after
    /// it began. If it is over by then it never has that moment: one that no
    /// sunrise sees is kept on the day it began, and others on the day after.
    pub fn date(self, tithi: Span, site: &Site) -> Date {
        let one = jiff::Span::new().days(1);
        let mut date = site.local(tithi.start).date().saturating_sub(one);
        while self.moment(date, site) < tithi.start {
            date = date.saturating_add(one);
        }
        let early = matches!(self, Kala::Sunrise | Kala::Morning | Kala::Ekadashi);
        if early && tithi.end <= self.moment(date, site) {
            return date.saturating_sub(one);
        }
        if self == Kala::Ekadashi {
            let next = date.saturating_add(one);
            if tithi.holds(site.sun(next).rise) {
                return next;
            }
            if Limb::Tithi.after(tithi).end < site.sun(next).rise {
                return date.saturating_sub(one);
            }
        }
        if self == Kala::Janmashtami {
            let next = date.saturating_add(one);
            let rohini = |d: Date| Limb::Nakshatra.at(self.moment(d, site)) == 3;
            if !rohini(date) && rohini(next) && tithi.holds(site.sun(next).rise) {
                return next;
            }
        }
        if self == Kala::Holika {
            // Bhadra is the first half of the full moon's tithi.
            let bhadra_ends = Limb::Karana.span(tithi.start + 60.0).end;
            let next = date.saturating_add(one);
            let sun = site.sun(next);
            if bhadra_ends > Kala::Midnight.moment(date, site)
                && tithi.holds(sun.rise + (sun.set - sun.rise) * 7.0 / 8.0)
            {
                return next;
            }
        }
        date
    }
}

/// What a day is known for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kept {
    /// By its place in `names::FESTIVALS`.
    Festival(usize),
    /// By amanta month and half: 0 to 23, or 24 and 25 in an adhika month.
    Ekadashi(usize),
    Purnima,
    Amavasya,
    Pradosh,
    Sankashti,
    /// The Sun enters this sign.
    Sankranti(u32),
    /// Only one that can be seen from the place.
    Eclipse(Eclipse),
}

impl Kept {
    /// Worth a mark in the month: everything but the fasts of each month.
    pub fn is_major(self) -> bool {
        matches!(self, Kept::Festival(_) | Kept::Eclipse(_))
    }
}

/// Every festival, fast, sankranti and eclipse from `from` to `to`, in order, by the
/// sunrises and sunsets of the place.
pub fn kept(from: Date, to: Date, site: &Site) -> Vec<(Date, Kept)> {
    let two = jiff::Span::new().days(2);
    let start = site.midnight(from.saturating_sub(two));
    let end = site.midnight(to.saturating_add(two));
    let mut found = Vec::new();
    for tithi in Limb::Tithi.between(start, end) {
        let n = tithi.index;
        let month = Month::of(tithi);
        let mut add = |kala: Kala, what: Kept| found.push((kala.date(tithi, site), what));
        for (i, f) in FESTIVALS.iter().enumerate() {
            if f.month == month.amanta && f.tithi == n && !month.adhika {
                add(f.kala, Kept::Festival(i));
            }
        }
        match n {
            10 | 25 => {
                let half = usize::from(n == 25);
                let first = if month.adhika { 24 } else { month.amanta as usize * 2 };
                add(Kala::Ekadashi, Kept::Ekadashi(first + half));
            }
            12 | 27 => add(Kala::Dusk, Kept::Pradosh),
            14 => add(Kala::Sunrise, Kept::Purnima),
            18 => add(Kala::Moonrise, Kept::Sankashti),
            29 => add(Kala::Sunrise, Kept::Amavasya),
            _ => {}
        }
    }
    for sign in Limb::SunSign.between(start, end) {
        // After sunset it is kept on the next day.
        found.push((Kala::Dusk.date(sign, site), Kept::Sankranti(sign.index)));
    }
    let seen = eclipses(start, end, site).into_iter().filter(|e| e.seen.is_some());
    found.extend(seen.map(|e| (e.date(site), Kept::Eclipse(e))));
    found.retain(|(date, _)| (from..=to).contains(date));
    found.sort_by_key(|(date, what)| (*date, !what.is_major()));
    found
}
