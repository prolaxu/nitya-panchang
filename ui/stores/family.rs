//! The birthdays, anniversaries and shraddha of the family, by tithi.

use crate::lang::plain;
use crate::people::{self, KINDS, Kind, Person};
use crate::places::Place;
use crate::voice::Voice;
use jiff::civil::Date;
use std::path::PathBuf;

/// The most people the page has room for.
const MOST: usize = 60;

#[derive(ruvi::Item)]
pub struct Relative {
    pub name: String,
    pub kind: String,
    /// Its lunar month and tithi.
    pub lunar: String,
    pub next: String,
    pub left: String,
    /// Asked to be removed once; a second click does it.
    pub going: bool,
    on: Option<Date>,
}

#[derive(ruvi::Item)]
pub struct KindChoice {
    pub name: String,
    pub chosen: bool,
}

#[derive(ruvi::Store)]
pub struct Family {
    #[ruvi(max = 60)]
    pub rows: Vec<Relative>,

    pub adding: bool,
    pub name: String,
    pub date: String,
    pub time: String,
    pub place: String,
    pub bad: bool,
    #[ruvi(max = 3)]
    pub kinds: Vec<KindChoice>,

    /// In the order of the rows.
    people: Vec<Person>,
    kind: Kind,
    spot: Option<Place>,
    file: Option<PathBuf>,
    voice: Voice,
}

impl Family {
    /// Reads the file; without one nothing is kept, as in tests.
    pub fn load(&mut self, file: Option<PathBuf>) {
        self.people = file.as_deref().map(people::load).unwrap_or_default();
        self.file = file;
    }

    pub fn open(&mut self, voice: &Voice) {
        self.voice = voice.clone();
        self.show();
    }

    fn show(&mut self) {
        let voice = &self.voice;
        let today = voice.today();
        let next = |p: Person| (p.next(today, &voice.site), p);
        let mut all: Vec<(Option<Date>, Person)> = self.people.drain(..).map(next).collect();
        all.sort_by_key(|(on, _)| on.unwrap_or(Date::MAX));
        let row = |(on, p): &(Option<Date>, Person)| {
            let (month, tithi) = p.lunar();
            Relative {
                name: p.name.clone(),
                kind: voice.name("kinds", p.kind as usize).into(),
                lunar: format!("{} {}", voice.half_month(month, tithi), voice.tithi(tithi)),
                next: on.map(|d| format!("{} {}, {}", voice.digits(d.day()), voice.month_year(d), voice.weekday(d))).unwrap_or_default(),
                left: on.map(|d| voice.days_to(d, today)).unwrap_or_default(),
                going: false,
                on: *on,
            }
        };
        self.rows = all.iter().take(MOST).map(row).collect();
        self.people = all.into_iter().map(|(_, p)| p).collect();
        let kind = |k: &Kind| KindChoice { name: voice.name("kinds", *k as usize).into(), chosen: *k == self.kind };
        self.kinds = KINDS.iter().map(kind).collect();
        self.place = self.spot.as_ref().map(|s| s.name.clone()).unwrap_or_default();
    }

    /// Opens the form, at first with the place of the panchang.
    pub fn add(&mut self) {
        self.adding = true;
        self.bad = false;
        self.name.clear();
        self.date.clear();
        self.time.clear();
        self.kind = Kind::Birthday;
        let set = &self.voice.set;
        self.spot = Some(Place {
            name: set.place.clone(),
            area: String::new(),
            lat: set.lat,
            lon: set.lon,
            zone: set.zone.clone(),
        });
        self.show();
        ruvi::focus("almanac.family.name");
    }

    pub fn cancel(&mut self) {
        self.adding = false;
    }

    pub fn pick_kind(&mut self, index: usize) {
        self.kind = KINDS.get(index).copied().unwrap_or_default();
        self.show();
    }

    pub fn set_place(&mut self, place: Place) {
        self.spot = Some(place);
        self.show();
    }

    pub fn save(&mut self) -> Result<(), std::io::Error> {
        let (date, time) = (people::date(&plain(&self.date)), people::time(&plain(&self.time)));
        // Without a time, noon: right for the tithi more often than not.
        let time = if self.time.trim().is_empty() { Some(jiff::civil::time(12, 0, 0, 0)) } else { time };
        let name = self.name.trim();
        let (Some(date), Some(time), Some(spot), false) = (date, time, &self.spot, name.is_empty()) else {
            self.bad = true;
            return Ok(());
        };
        if self.people.len() >= MOST {
            return Ok(());
        }
        self.people.push(Person {
            name: name.into(),
            kind: self.kind,
            date,
            time,
            place: spot.name.clone(),
            lat: spot.lat,
            lon: spot.lon,
            zone: spot.zone.clone(),
        });
        self.adding = false;
        self.show();
        self.keep()
    }

    pub fn remove(&mut self, index: usize) -> Result<(), std::io::Error> {
        let sure = self.rows.get(index).is_some_and(|r| r.going);
        for (i, row) in self.rows.iter_mut().enumerate() {
            row.going = i == index;
        }
        if !sure || index >= self.people.len() {
            return Ok(());
        }
        self.people.remove(index);
        self.show();
        self.keep()
    }

    fn keep(&self) -> Result<(), std::io::Error> {
        self.file.as_deref().map_or(Ok(()), |f| people::save(&self.people, f))
    }

    pub fn on_error(&mut self, error: String) {
        eprintln!("could not save the family: {error}");
    }

    pub fn people(&self) -> &[Person] {
        &self.people
    }

    pub fn next(&self, index: usize) -> Option<Date> {
        self.rows.get(index)?.on
    }
}

/// The days of the next ten years on which each is kept, for a calendar file:
/// calendars themselves can't count by tithi.
pub fn ten_years(voice: &Voice, people: &[Person]) -> Vec<(Date, String)> {
    let today = voice.today();
    let last = today.saturating_add(jiff::Span::new().years(10));
    let mut days = Vec::new();
    for p in people {
        let what = format!("{} ({})", p.name, voice.name("kinds", p.kind as usize));
        let mut from = today;
        while let Some(on) = p.next(from, &voice.site).filter(|d| *d <= last) {
            days.push((on, what.clone()));
            from = on.saturating_add(jiff::Span::new().days(30));
        }
    }
    days.sort();
    days
}
