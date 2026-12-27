//! What the user chose, and dates, times and names put in words by it.

use crate::eclipse::Eclipse;
use crate::astro::Span;
use crate::lang::Lang;
use crate::names;
use crate::panchang::{Day, Kept, Month, Site, Slot};
use crate::puja::Puja;
use crate::settings::Settings;
use jiff::civil::Date;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
pub struct Voice {
    pub set: Settings,
    pub site: Site,
    pub lang: Arc<Lang>,
    /// A moment that stands still, for tests.
    pub still: Option<f64>,
}

impl Default for Voice {
    fn default() -> Self {
        Voice::new(Settings::default(), None)
    }
}

impl Voice {
    pub fn new(set: Settings, still: Option<f64>) -> Voice {
        Voice { site: set.site(), lang: Arc::new(Lang::new(set.lang)), set, still }
    }

    pub fn now(&self) -> f64 {
        self.still.unwrap_or_else(|| {
            let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            since.map_or(0.0, |d| d.as_secs_f64())
        })
    }

    pub fn today(&self) -> Date {
        self.site.local(self.now()).date()
    }

    /// Text or a number, with the digits the user chose.
    pub fn digits(&self, text: impl ToString) -> String {
        let text = text.to_string();
        if self.set.own_digits { self.lang.digits(&text) } else { text }
    }

    pub fn word(&self, key: &str) -> String {
        self.digits(self.lang.word(key))
    }

    pub fn name(&self, key: &str, index: usize) -> &'static str {
        self.lang.name(key, index)
    }

    pub fn fill(&self, key: &str, with: &[&str]) -> String {
        self.digits(self.lang.fill(key, with))
    }

    // Time.

    pub fn clock(&self, t: f64) -> String {
        // To the nearest minute, as almanacs do.
        let z = self.site.local(t + 30.0);
        let (h, m) = (z.hour(), z.minute());
        self.digits(if self.set.clock_24 {
            format!("{h:02}:{m:02}")
        } else {
            format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" })
        })
    }

    /// With the weekday if it isn't on `date`.
    pub fn clock_on(&self, t: f64, date: Date) -> String {
        let on = self.site.local(t + 30.0).date();
        if on == date { self.clock(t) } else { format!("{} {}", self.clock(t), self.short_weekday(on)) }
    }

    pub fn slot(&self, s: Slot) -> String {
        format!("{} – {}", self.clock(s.start), self.clock(s.end))
    }

    /// The same, with the weekday of what isn't on `date`.
    pub fn slot_on(&self, s: Slot, date: Date) -> String {
        format!("{} – {}", self.clock_on(s.start, date), self.clock_on(s.end, date))
    }

    /// The same, with the weekday once if all of it is on another day.
    pub fn slot_of(&self, s: Slot, date: Date) -> String {
        let on = |t: f64| self.site.local(t + 30.0).date();
        if on(s.start) != date && on(s.start) == on(s.end) {
            format!("{} {}", self.short_weekday(on(s.start)), self.slot(s))
        } else {
            self.slot_on(s, date)
        }
    }

    pub fn length(&self, seconds: f64) -> String {
        let minutes = (seconds / 60.0).ceil().max(1.0) as i64;
        match (minutes / 60, minutes % 60) {
            (0, m) => self.fill("minutes", &[&m.to_string()]),
            (h, m) => self.fill("hours", &[&h.to_string(), &m.to_string()]),
        }
    }

    pub fn left(&self, seconds: f64) -> String {
        self.lang.fill("left", &[&self.length(seconds)])
    }

    pub fn until(&self, end: f64, date: Date) -> String {
        self.lang.fill("until", &[&self.clock_on(end, date)])
    }

    // Dates.

    pub fn weekday(&self, date: Date) -> &'static str {
        self.name("weekdays", date.weekday().to_sunday_zero_offset() as usize)
    }

    pub fn short_weekday(&self, date: Date) -> &'static str {
        self.name("short_weekdays", date.weekday().to_sunday_zero_offset() as usize)
    }

    /// December 2026
    pub fn month_year(&self, date: Date) -> String {
        format!("{} {}", self.name("gregorian", date.month() as usize - 1), self.digits(date.year()))
    }

    /// 24 December
    pub fn day_month(&self, date: Date) -> String {
        format!("{} {}", self.digits(date.day()), self.name("gregorian", date.month() as usize - 1))
    }

    /// Today, one day, 5 days.
    pub fn days_to(&self, date: Date, from: Date) -> String {
        match (date - from).get_days() {
            0 if from == self.today() => self.word("today"),
            0 => self.word("this_day"),
            1 => self.word("one_day"),
            n => self.fill("days", &[&n.to_string()]),
        }
    }

    // Names.

    pub fn tithi(&self, index: u32) -> &'static str {
        self.name("tithis", names::tithi(index))
    }

    pub fn sign(&self, index: u32) -> &'static str {
        self.name("signs", index as usize)
    }

    pub fn nakshatra(&self, index: u32) -> &'static str {
        self.name("nakshatras", index as usize)
    }

    /// The month of a day with this tithi, by where the months end.
    pub fn lunar_month(&self, month: Month, tithi: u32) -> String {
        let n = if self.set.amanta { month.amanta } else { month.purnimanta(tithi) };
        let name = self.name("lunar_months", n as usize);
        if month.adhika { format!("{} {name}", self.lang.word("adhika")) } else { name.into() }
    }

    /// Pausha Krishna
    pub fn half_month(&self, month: Month, tithi: u32) -> String {
        format!("{} {}", self.lunar_month(month, tithi), self.name("paksha", usize::from(tithi >= 15)))
    }

    pub fn month_of(&self, day: &Day) -> String {
        self.lunar_month(day.month, day.tithi[0].index)
    }

    pub fn kept(&self, what: Kept) -> String {
        let kind = |i| self.name("kept", i);
        match what {
            Kept::Festival(n) => self.name("festivals", n).into(),
            Kept::Ekadashi(n) => format!("{} {}", self.name("ekadashis", n), kind(0)),
            Kept::Purnima => self.tithi(14).into(),
            Kept::Amavasya => self.tithi(29).into(),
            Kept::Pradosh => kind(1).into(),
            Kept::Sankashti => kind(2).into(),
            Kept::Eclipse(e) => self.name("grahan", usize::from(e.moon)).into(),
            Kept::Sankranti(n) => format!("{} {}", self.sign(n), kind(3)),
        }
    }

    /// Saphala Ekadashi: break the fast
    pub fn puja(&self, p: &Puja) -> String {
        format!("{}{} {}", self.kept(p.of), self.colon(), self.name("puja", p.act as usize))
    }

    /// Partial Chandra Grahan, as seen from the place.
    pub fn eclipse(&self, e: &Eclipse) -> String {
        let name = self.kept(Kept::Eclipse(*e));
        match e.seen {
            Some(s) => format!("{} {name}", self.name("depths", s.depth as usize)),
            None => name,
        }
    }

    /// Between a name and what is said of it. Sanskrit names end in a sign
    /// that looks like a colon.
    pub fn colon(&self) -> &'static str {
        if self.lang.code == "sa" { " –" } else { ":" }
    }

    /// The Moon's signs, each with its end if that is before `end`.
    pub fn moon_signs(&self, day: &Day) -> String {
        let one = |s: &Span| {
            let name = self.sign(s.index);
            if s.end < day.next_rise { format!("{name} ({})", self.until(s.end, day.date)) } else { name.into() }
        };
        day.moon_sign.iter().map(one).collect::<Vec<String>>().join(", ")
    }
}
