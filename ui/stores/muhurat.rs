//! Good days for a wedding, a new home, a vehicle or property, three months
//! at a time.

use crate::muhurta::{self, PURPOSES};
use crate::voice::Voice;
use jiff::civil::Date;

#[derive(ruvi::Item)]
pub struct PurposeChoice {
    pub name: String,
    pub chosen: bool,
}

#[derive(ruvi::Item)]
pub struct GoodDay {
    pub date: String,
    pub weekday: String,
    pub time: String,
    /// The nakshatra and tithi of that time.
    pub stars: String,
    on: Date,
}

#[derive(ruvi::Item)]
pub struct ClosedTime {
    pub dates: String,
    pub why: String,
}

#[derive(ruvi::Store)]
pub struct Muhurat {
    pub title: String,
    pub count: String,
    #[ruvi(max = 4)]
    pub purposes: Vec<PurposeChoice>,
    #[ruvi(max = 93)]
    pub days: Vec<GoodDay>,
    #[ruvi(max = 14)]
    pub closed: Vec<ClosedTime>,

    purpose: usize,
    /// The first day of the first month.
    from: Date,
    voice: Voice,
}

impl Muhurat {
    pub fn open(&mut self, voice: &Voice, from: Date, purpose: usize) {
        self.voice = voice.clone();
        self.from = super::in_range(from).first_of_month();
        self.purpose = purpose.min(PURPOSES.len() - 1);
        let last = self.from.saturating_add(jiff::Span::new().months(2));
        self.title = format!("{} – {}", voice.month_year(self.from), voice.month_year(last));
        let choice = |i| PurposeChoice { name: voice.name("purposes", i).into(), chosen: i == self.purpose };
        self.purposes = (0..PURPOSES.len()).map(choice).collect();

        // Not the days of this month that are over.
        let today = voice.today();
        let from = if today.first_of_month() == self.from { today } else { self.from };
        let found = muhurta::find(PURPOSES[self.purpose], from, last.last_of_month(), &voice.site);
        let names = |all: &[u32], name: &dyn Fn(u32) -> &'static str| {
            all.iter().map(|n| name(*n)).collect::<Vec<_>>().join(", ")
        };
        let day = |g: &muhurta::Good| GoodDay {
            date: voice.day_month(g.date),
            weekday: voice.weekday(g.date).into(),
            time: voice.slot_on(g.slot, g.date),
            stars: format!(
                "{}  ·  {}",
                names(&g.nakshatra, &|n| voice.nakshatra(n)),
                names(&g.tithi, &|n| voice.tithi(n))
            ),
            on: g.date,
        };
        self.days = found.good.iter().map(day).collect();
        self.count = voice.fill("good_days", &[&found.good.len().to_string()]);
        let closed = |(a, b, why): &(Date, Date, muhurta::Why)| ClosedTime {
            dates: if a == b { voice.day_month(*a) } else { format!("{} – {}", voice.day_month(*a), voice.day_month(*b)) },
            why: voice.name("closed_why", *why as usize).into(),
        };
        self.closed = found.closed.iter().map(closed).collect();
    }

    pub fn step(&mut self, months: i32) {
        let from = self.from.saturating_add(jiff::Span::new().months(months));
        self.open(&self.voice.clone(), from, self.purpose);
    }

    pub fn pick(&mut self, purpose: usize) {
        self.open(&self.voice.clone(), self.from, purpose);
    }

    pub fn date(&self, index: usize) -> Option<Date> {
        self.days.get(index).map(|d| d.on)
    }

    /// The purpose and its hours on a day of the list.
    pub fn about(&self, index: usize) -> (String, String) {
        let purpose = self.purposes.iter().find(|p| p.chosen).map(|p| p.name.clone());
        (purpose.unwrap_or_default(), self.days.get(index).map(|d| d.time.clone()).unwrap_or_default())
    }

    /// Where it opens next.
    pub fn go_to(&mut self, from: Date) {
        self.from = from;
    }

    pub fn state(&self) -> (Date, usize) {
        (self.from, self.purpose)
    }
}
