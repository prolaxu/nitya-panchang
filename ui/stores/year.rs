//! The festivals and fasts of a year, month by month.

use crate::astro::Limb;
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
    /// The first of those that are over, which come after the others.
    pub earlier: bool,
    past: bool,
}

#[derive(ruvi::Item)]
pub struct YearDay {
    pub day: String,
    pub weekday: String,
    /// The most important of the day, and what else it is.
    pub name: String,
    pub also: String,
    /// How long until then; empty if it is over.
    pub left: String,
    pub major: bool,
    pub ekadashi: bool,
    pub past: bool,
    pub today: bool,
    on: Date,
}

/// All, or only one kind.
#[derive(ruvi::Item)]
pub struct Sort {
    pub name: String,
    pub chosen: bool,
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
    #[ruvi(max = 8)]
    pub sorts: Vec<Sort>,
    /// The next festival from today, while its year is this one.
    pub next_name: String,
    pub next_date: String,
    pub next_left: String,
    pub next_phase: u32,
    /// In the order of the calendar and without a choice, to print.
    pub plain: bool,
    #[ruvi(max = 12)]
    pub months: Vec<YearMonth>,
    /// All of the year, also those that can't be seen.
    #[ruvi(max = 7)]
    pub eclipses: Vec<YearEclipse>,

    year: i16,
    sort: usize,
    coming: Option<(Date, Kept)>,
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
        let today = voice.today();
        let soon = today.saturating_add(jiff::Span::new().days(150));
        let festival = |(_, k): &(Date, Kept)| matches!(k, Kept::Festival(_));
        let current = self.year == today.year() && !self.plain;
        self.coming = if current { kept(today, soon, &voice.site).into_iter().find(festival) } else { None };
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

    pub fn pick_sort(&mut self, index: usize) {
        self.sort = index;
        self.find();
    }

    /// The day of the next festival.
    pub fn next(&self) -> Option<Date> {
        self.coming.map(|(on, _)| on)
    }

    /// Whether the chosen kind has it.
    fn sorted(&self, k: Kept) -> bool {
        match self.sort {
            1 => matches!(k, Kept::Festival(_)),
            2 => matches!(k, Kept::Ekadashi(_)),
            3 => k == Kept::Pradosh,
            4 => k == Kept::Sankashti,
            5 => matches!(k, Kept::Purnima | Kept::Amavasya),
            6 => matches!(k, Kept::Sankranti(_)),
            // The eclipses have a list of their own.
            7 => false,
            _ => true,
        }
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
        for (on, what) in self.all.iter().filter(|(_, k)| self.sorted(*k) && fits(*k)) {
            let (name, major) = (self.voice.kept(*what), what.is_major());
            // All of a day in one place, a festival first.
            if let Some(d) = months.last_mut().and_then(|m| m.days.last_mut()).filter(|d| d.on == *on) {
                let other = if major && !d.major { std::mem::replace(&mut d.name, name) } else { name };
                d.also += if d.also.is_empty() { "" } else { "  ·  " };
                d.also += &other;
                d.major |= major;
                d.ekadashi |= matches!(what, Kept::Ekadashi(_));
                continue;
            }
            let day = YearDay {
                day: self.voice.digits(on.day()),
                weekday: self.voice.short_weekday(*on).into(),
                name,
                also: String::new(),
                left: if *on < today { String::new() } else { self.voice.days_to(*on, today) },
                major,
                ekadashi: matches!(what, Kept::Ekadashi(_)),
                past: *on < today,
                today: *on == today,
                on: *on,
            };
            match months.last_mut() {
                Some(m) if on.month() == last => m.days.push(day),
                _ => {
                    last = on.month();
                    let name = self.voice.name("gregorian", last as usize - 1).into();
                    let past = !self.plain && on.year() == today.year() && on.month() < today.month();
                    months.push(YearMonth { name, days: vec![day], earlier: false, past });
                }
            }
        }
        months.sort_by_key(|m| m.past);
        if let Some(m) = months.iter_mut().find(|m| m.past) {
            m.earlier = true;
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
        self.eclipses = self.shadows.iter().filter(|e| matches!(self.sort, 0 | 7) && fits(Kept::Eclipse(**e))).map(eclipse).collect();
        let kind = |i| voice.name("kept", i).to_string();
        let moons = format!("{} · {}", voice.tithi(14), voice.tithi(29));
        let names = [voice.word("all"), voice.word("year"), kind(0), kind(1), kind(2), moons, kind(3), voice.word("eclipses")];
        self.sorts = names.into_iter().enumerate().map(|(i, name)| Sort { name, chosen: i == self.sort }).collect();
        // Not while something else is looked for.
        let next = self.coming.filter(|_| wanted.is_empty() && self.sort < 2);
        self.next_name = next.map(|(_, k)| voice.kept(k)).unwrap_or_default();
        self.next_date = next.map(|(on, _)| format!("{} {}, {}", voice.digits(on.day()), voice.month_year(on), voice.weekday(on))).unwrap_or_default();
        self.next_left = next.map(|(on, _)| voice.days_to(on, today)).unwrap_or_default();
        self.next_phase = next.map_or(0, |(on, _)| Limb::Tithi.at(voice.site.sun(on).rise));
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
