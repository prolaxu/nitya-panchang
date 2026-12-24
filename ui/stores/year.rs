//! The festivals and fasts of a year, month by month.

use crate::eclipse::{Eclipse, eclipses};
use crate::lang::Lang;
use crate::panchang::{Kept, MAX_YEAR, MIN_YEAR, kept};
use crate::voice::Voice;
use jiff::civil::Date;

#[derive(ruvi::Item)]
pub struct YearMonth {
    pub name: String,
    #[ruvi(max = 24)]
    pub days: Vec<YearDay>,
}

#[derive(ruvi::Item)]
pub struct YearDay {
    pub day: String,
    pub weekday: String,
    pub name: String,
    pub major: bool,
    pub past: bool,
    on: Date,
}

#[derive(ruvi::Item)]
pub struct YearEclipse {
    pub date: String,
    pub name: String,
    /// Empty if it can't be seen from the place.
    pub time: String,
    pub sutak: String,
    on: Date,
}

#[derive(ruvi::Store)]
pub struct Year {
    pub title: String,
    pub search: String,
    #[ruvi(max = 12)]
    pub months: Vec<YearMonth>,
    /// All of the year, also those that can't be seen.
    #[ruvi(max = 7)]
    pub eclipses: Vec<YearEclipse>,

    year: i16,
    all: Vec<(Date, Kept)>,
    shadows: Vec<Eclipse>,
    voice: Voice,
}

impl Year {
    pub fn open(&mut self, voice: &Voice, year: i16) {
        self.voice = voice.clone();
        self.year = year.clamp(MIN_YEAR, MAX_YEAR);
        let day = |m, d| Date::new(self.year, m, d).unwrap_or_default();
        self.all = kept(day(1, 1), day(12, 31), &voice.site);
        let next = day(12, 31).saturating_add(jiff::Span::new().days(1));
        self.shadows = eclipses(voice.site.midnight(day(1, 1)), voice.site.midnight(next), &voice.site);
        self.title = voice.digits(self.year);
        self.find();
    }

    /// Where it opens next.
    pub fn go_to(&mut self, year: i16) {
        self.year = year;
    }

    pub fn year(&self) -> i16 {
        self.year
    }

    pub fn step(&mut self, years: i32) {
        let year = self.year.saturating_add(years as i16);
        self.open(&self.voice.clone(), year);
    }

    /// Shows what matches the search, in the chosen language or in English.
    pub fn find(&mut self) {
        let english = Voice { lang: Lang::new("en").into(), ..self.voice.clone() };
        let wanted = self.search.trim().to_lowercase();
        let fits = |k: Kept| {
            let has = |voice: &Voice| voice.kept(k).to_lowercase().contains(&wanted);
            wanted.is_empty() || has(&self.voice) || has(&english)
        };
        let today = self.voice.today();
        let mut months: Vec<YearMonth> = Vec::new();
        let mut last = 0;
        for (on, what) in self.all.iter().filter(|(_, k)| fits(*k)) {
            let day = YearDay {
                day: self.voice.digits(on.day()),
                weekday: self.voice.short_weekday(*on).into(),
                name: self.voice.kept(*what),
                major: what.is_major(),
                past: *on < today,
                on: *on,
            };
            match months.last_mut() {
                Some(m) if on.month() == last => m.days.push(day),
                _ => {
                    last = on.month();
                    let name = self.voice.name("gregorian", last as usize - 1).into();
                    months.push(YearMonth { name, days: vec![day] });
                }
            }
        }
        self.months = months;
        let voice = &self.voice;
        let eclipse = |e: &Eclipse| {
            let on = e.date(&voice.site);
            let slot = |s| voice.slot_on(s, on);
            YearEclipse {
                date: format!("{}, {}", voice.day_month(on), voice.short_weekday(on)),
                name: voice.eclipse(e),
                time: e.seen.map(|s| slot(s.slot)).unwrap_or_default(),
                sutak: e.kept().map(|s| format!("{}{} {}", voice.name("grahan_times", 2), voice.colon(), slot(s))).unwrap_or_default(),
                on,
            }
        };
        self.eclipses = self.shadows.iter().filter(|e| fits(Kept::Eclipse(**e))).map(eclipse).collect();
    }

    pub fn eclipse_date(&self, index: usize) -> Option<Date> {
        self.eclipses.get(index).map(|e| e.on)
    }

    pub fn date(&self, month: usize, day: usize) -> Option<Date> {
        Some(self.months.get(month)?.days.get(day)?.on)
    }

    /// Every day of the year with its name, for a calendar file.
    pub fn list(voice: &Voice, year: i16) -> Vec<(Date, String)> {
        let mut y = Year::default();
        y.open(voice, year);
        let name = |on: Date, k: Kept| match k {
            Kept::Eclipse(e) => {
                let time = e.seen.map(|s| voice.slot_on(s.slot, on)).unwrap_or_default();
                format!("{} {time}", voice.eclipse(&e))
            }
            _ => voice.kept(k),
        };
        y.all.iter().map(|(on, k)| (*on, name(*on, *k))).collect()
    }
}
