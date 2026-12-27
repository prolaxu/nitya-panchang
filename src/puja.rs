//! When the things of a fast or festival are done: the fast is broken, the
//! puja held, the rakhi tied. Times are Unix seconds.

use crate::astro::{Limb, Span, lagna_reaches, rise_set};
use crate::names::{FESTIVALS, karana};
use crate::panchang::{Kept, Site, Slot};
use jiff::civil::Date;

/// What is done, in the order of the list `puja` in `lang/`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    BreakFast,
    Moonrise,
    Evening,
    Midnight,
    Lakshmi,
    Midday,
    Morning,
    Afternoon,
    Vijaya,
    Rakhi,
    Fire,
    EveningArghya,
    MorningArghya,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Puja {
    pub of: Kept,
    pub act: Act,
    pub start: f64,
    /// None for what is one moment, like moonrise.
    pub end: Option<f64>,
}

/// The day and the night after it, cut as the rules cut them.
struct Parts {
    rise: f64,
    set: f64,
    next_rise: f64,
}

impl Parts {
    fn new(date: Date, site: &Site) -> Parts {
        let sun = site.sun(date);
        Parts { rise: sun.rise, set: sun.set, next_rise: site.sun(after(date)).rise }
    }

    /// From `a` to `b` of the day's `of` equal parts.
    fn day(&self, a: f64, b: f64, of: f64) -> Slot {
        let part = (self.set - self.rise) / of;
        Slot { start: self.rise + a * part, end: self.rise + b * part }
    }

    /// Pradosh: the first fifth of the night.
    fn dusk(&self) -> Slot {
        Slot { start: self.set, end: self.set + (self.next_rise - self.set) / 5.0 }
    }

    /// Nishita: the eighth of the night's fifteen muhurtas.
    fn midnight(&self) -> Slot {
        let part = (self.next_rise - self.set) / 15.0;
        Slot { start: self.set + 7.0 * part, end: self.set + 8.0 * part }
    }

    /// The tithi of this number in force at some time from sunrise to sunrise.
    fn tithi(&self, index: u32) -> Option<Span> {
        Limb::Tithi.between(self.rise, self.next_rise).into_iter().find(|t| t.index == index)
    }
}

fn after(date: Date) -> Date {
    date.saturating_add(jiff::Span::new().days(1))
}

/// What both have in common.
fn both(a: Slot, start: f64, end: f64) -> Option<Slot> {
    let slot = Slot { start: a.start.max(start), end: a.end.min(end) };
    (slot.start < slot.end).then_some(slot)
}

/// `a` while the tithi lasts, or all of it if they don't meet.
fn within(a: Slot, tithi: Option<Span>) -> Slot {
    tithi.and_then(|t| both(a, t.start, t.end)).unwrap_or(a)
}

/// A puja of the day keeps its hour also if the tithi only begins in it, but
/// is over when the tithi is.
fn until_end(a: Slot, tithi: Option<Span>) -> Slot {
    tithi.and_then(|t| both(a, a.start, t.end)).unwrap_or(a)
}

/// When Bhadra, the karana Vishti, begins and ends, if any of it is between
/// `from` and `to`.
pub fn bhadra(from: f64, to: f64) -> Option<Slot> {
    let vishti = |k: &Span| karana(k.index) == 6 && k.start < to;
    Limb::Karana.between(from, to).into_iter().find(vishti).map(|k| Slot { start: k.start, end: k.end })
}

/// When an Ekadashi's fast, kept on `date`, is broken on the day after: not
/// in the first quarter of the twelfth tithi (Hari Vasara), before that tithi
/// ends, best in the first fifth of the day, and else after its middle one.
pub fn break_fast(date: Date, site: &Site) -> Slot {
    let day = Parts::new(after(date), site);
    let morning = day.day(0.0, 1.0, 5.0);
    let from = site.sun(date).rise;
    let twelfth = Limb::Tithi.between(from, day.next_rise).into_iter().find(|t| t.index % 15 == 11);
    let Some(t) = twelfth.filter(|t| t.end > day.rise) else {
        return morning;
    };
    let allowed = t.start + (t.end - t.start) / 4.0;
    both(morning, allowed, t.end)
        .or_else(|| both(day.day(3.0, 4.0, 5.0), allowed, t.end))
        .or_else(|| both(Slot { start: day.rise, end: day.set }, allowed, t.end))
        .unwrap_or(morning)
}

/// What is done on `date` for something kept on it. Nothing where the Sun
/// doesn't rise or set, as all of it goes by that.
pub fn pujas(date: Date, of: Kept, site: &Site) -> Vec<Puja> {
    if !site.sun(date).real || !site.sun(after(date)).real {
        return Vec::new();
    }
    let day = || Parts::new(date, site);
    let one = |act: Act, slot: Slot| vec![Puja { of, act, start: slot.start, end: Some(slot.end) }];
    let moment = |act: Act, start: f64| Puja { of, act, start, end: None };
    let moonrise = || {
        let up = rise_set(true, true, site.lat, site.lon, site.sun(date).rise);
        up.map(|t| moment(Act::Moonrise, t)).into_iter().collect()
    };
    let festival = match of {
        Kept::Ekadashi(_) => return one(Act::BreakFast, break_fast(date, site)),
        Kept::Pradosh => {
            let day = day();
            let tithi = day.tithi(12).or_else(|| day.tithi(27));
            return one(Act::Evening, within(day.dusk(), tithi));
        }
        Kept::Sankashti => return moonrise(),
        Kept::Festival(i) => &FESTIVALS[i],
        _ => return Vec::new(),
    };
    let day = day();
    let tithi = day.tithi(festival.tithi);
    match (festival.month, festival.tithi) {
        // Ram Navami and Ganesh Chaturthi.
        (0, 8) | (5, 3) => one(Act::Midday, until_end(day.day(2.0, 3.0, 5.0), tithi)),
        // Raksha Bandhan: after Bhadra, while the full moon's tithi lasts.
        (4, 14) => {
            let free = bhadra(day.rise, day.next_rise).map_or(day.rise, |b| b.end);
            let until = tithi.map_or(day.set, |t| t.end).min(day.dusk().end);
            both(Slot { start: day.rise, end: until }, free, until).map_or(Vec::new(), |s| one(Act::Rakhi, s))
        }
        // Janmashtami and Maha Shivaratri.
        (4, 22) | (10, 28) => one(Act::Midnight, day.midnight()),
        // Hartalika Teej.
        (5, 2) => one(Act::Morning, until_end(day.day(0.0, 1.0, 5.0), tithi)),
        // Dussehra: the eleventh of the day's fifteen muhurtas.
        (6, 9) => one(Act::Vijaya, day.day(10.0, 11.0, 15.0)),
        // Karwa Chauth.
        (6, 18) => moonrise(),
        // Dhanteras and Diwali: best while Vrishabha, a sign that stands
        // still, rises.
        (6, 27) | (6, 29) => {
            let evening = within(day.dusk(), tithi);
            let rising = |sign: f64| lagna_reaches(sign * 30.0, site.lat, site.lon, day.set - 3.0 * 3600.0);
            let steady = rising(1.0).zip(rising(2.0)).and_then(|(a, b)| both(evening, a, b));
            let act = if festival.tithi == 29 { Act::Lakshmi } else { Act::Evening };
            one(act, steady.unwrap_or(evening))
        }
        // Bhai Dooj.
        (7, 1) => one(Act::Afternoon, until_end(day.day(3.0, 4.0, 5.0), tithi)),
        // Chhath: the setting Sun, and the next one rising.
        (7, 5) => vec![moment(Act::EveningArghya, day.set), moment(Act::MorningArghya, day.next_rise)],
        // Vasant Panchami: before noon.
        (10, 4) => one(Act::Morning, until_end(day.day(0.0, 1.0, 2.0), tithi)),
        // Holika Dahan: at dusk, or once Bhadra is over, before midnight.
        (11, 14) => {
            let dusk = day.dusk();
            let night = (day.set + day.next_rise) / 2.0;
            let slot = match bhadra(day.set, night) {
                Some(b) if b.end > dusk.start && b.start < dusk.end => {
                    both(Slot { start: b.end, end: dusk.end.max(night) }, day.set, if b.end < dusk.end { dusk.end } else { night })
                }
                _ => Some(dusk),
            };
            slot.map_or(Vec::new(), |s| one(Act::Fire, s))
        }
        _ => Vec::new(),
    }
}
