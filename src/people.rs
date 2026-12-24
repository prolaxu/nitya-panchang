//! Birthdays, anniversaries and shraddha, kept by tithi: the day each year
//! with the lunar month and tithi of the event. In a file beside the settings.

use crate::astro::{Limb, Span};
use crate::panchang::{Kala, Month, Site};
use crate::settings;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use std::path::Path;

/// In the order of the list `kinds` in `lang/`.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Kind {
    #[default]
    Birthday,
    Shraddha,
    Anniversary,
}

pub const KINDS: [Kind; 3] = [Kind::Birthday, Kind::Shraddha, Kind::Anniversary];

#[derive(Clone, PartialEq, Debug)]
pub struct Person {
    pub name: String,
    pub kind: Kind,
    pub date: Date,
    pub time: Time,
    /// Where it happened.
    pub place: String,
    pub lat: f64,
    pub lon: f64,
    pub zone: String,
}

impl Person {
    /// The moment of the event.
    pub fn moment(&self) -> f64 {
        let tz = TimeZone::get(&self.zone).unwrap_or(TimeZone::UTC);
        self.date.to_datetime(self.time).to_zoned_datetime(tz).map_or(0.0, |z| z.timestamp().as_second() as f64)
    }

    /// Its lunar month and tithi.
    pub fn lunar(&self) -> (Month, u32) {
        let tithi = Limb::Tithi.span(self.moment());
        (Month::of(tithi), tithi.index)
    }

    /// The first day from `from` on which it is kept at `site`: a birthday
    /// when the tithi is there at sunrise, a shraddha when it is there in the
    /// afternoon. Born in an extra month, it is kept in the usual one.
    pub fn next(&self, from: Date, site: &Site) -> Option<Date> {
        let (month, tithi) = self.lunar();
        let kala = if self.kind == Kind::Shraddha { Kala::Afternoon } else { Kala::Sunrise };
        let start = site.midnight(from);
        // Thirteen lunar months can part two of them, and one to be safe.
        let around = Limb::Tithi.when(f64::from(tithi) * 12.0, start);
        let mut date = (-1..=14).filter_map(|n| {
            let guess = around + f64::from(n) * 29.530_6 * 86_400.0;
            let begins = Limb::Tithi.when(f64::from(tithi) * 12.0, guess);
            let span: Span = Limb::Tithi.span(begins + 60.0);
            let there = Month::of(span);
            (there.amanta == month.amanta && !there.adhika).then(|| kala.date(span, site))
        });
        date.find(|d| *d >= from)
    }

    fn line(&self) -> String {
        let kind = KINDS.iter().position(|k| *k == self.kind).unwrap_or(0);
        let time = format!("{:02}:{:02}", self.time.hour(), self.time.minute());
        [
            &self.name,
            &kind.to_string(),
            &self.date.to_string(),
            &time,
            &self.place,
            &self.lat.to_string(),
            &self.lon.to_string(),
            &self.zone,
        ]
        .map(|s| s.replace(['\t', '\n', '\r'], " "))
        .join("\t")
    }

    fn read(line: &str) -> Option<Person> {
        let mut parts = line.split('\t');
        let mut next = || parts.next();
        let person = Person {
            name: next()?.to_string(),
            kind: *KINDS.get(next()?.parse::<usize>().ok()?)?,
            date: next()?.parse().ok()?,
            time: next()?.parse().ok()?,
            place: next()?.to_string(),
            lat: next()?.parse().ok()?,
            lon: next()?.parse().ok()?,
            zone: next()?.to_string(),
        };
        let fine = settings::valid(person.lat, person.lon) && TimeZone::get(&person.zone).is_ok() && known(person.date);
        fine.then_some(person)
    }
}

/// Whether the ephemeris has this day.
pub fn known(date: Date) -> bool {
    (1851..=2148).contains(&date.year())
}

/// One person a line; lines that make no sense are left out.
pub fn parse(text: &str) -> Vec<Person> {
    text.lines().filter_map(Person::read).collect()
}

pub fn text(people: &[Person]) -> String {
    people.iter().map(|p| p.line() + "\n").collect()
}

pub fn load(file: &Path) -> Vec<Person> {
    std::fs::read_to_string(file).map(|t| parse(&t)).unwrap_or_default()
}

pub fn save(people: &[Person], file: &Path) -> std::io::Result<()> {
    settings::write(file, &text(people))
}

/// A date as people type it: `24 12 1990`, `24/12/1990` or `1990-12-24`.
pub fn date(text: &str) -> Option<Date> {
    let mut parts = text.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty());
    let mut next = || parts.next()?.parse::<i16>().ok();
    let (a, b, c) = (next()?, next()?, next()?);
    let (day, year) = if a > 31 { (c, a) } else { (a, c) };
    if parts.next().is_some() {
        return None;
    }
    Date::new(year, b.try_into().ok()?, day.try_into().ok()?).ok().filter(|d| known(*d))
}

/// A time as people type it: `14:30`, `14.30` or `2:30 pm`.
pub fn time(text: &str) -> Option<Time> {
    let text = text.trim().to_lowercase();
    let digits = text.trim_end_matches(|c: char| c.is_alphabetic() || c == '.' || c.is_whitespace());
    let (h, m) = digits.split_once([':', '.', ' ']).unwrap_or((digits, "0"));
    let (h, m): (i8, i8) = (h.trim().parse().ok()?, m.trim().parse().ok()?);
    let half = text[digits.len()..].replace(['.', ' '], "");
    let h = match (half.as_str(), h) {
        ("", h) => h,
        ("am", 1..=12) => h % 12,
        ("pm", 1..=12) => h % 12 + 12,
        _ => return None,
    };
    Time::new(h, m, 0, 0).ok()
}
