//! Where the nine grahas are: at one moment, with nakshatra, pada and a chart,
//! or on every day of a month, and when they enter a new rashi. The time is
//! now, one of the day, sunrise or sunset. And the panchang of half a month in
//! a table, as in the printed ones.

use crate::astro::{Graha, Limb, Span, grahas, lagna, lagna_starts};
use crate::lang::plain;
use crate::names;
use crate::panchang::{Day, Kept, Month, kept};
use crate::puja::bhadra;
use crate::typed;
use crate::voice::Voice;
use jiff::civil::{Date, Time};

#[derive(ruvi::Item)]
pub struct DegreePlace {
    pub degree: String,
    pub sign: String,
    pub retrograde: bool,
}

/// A graha at one moment, as astrology programs write it: 07° Dhanu 56′ 04″.
#[derive(ruvi::Item)]
pub struct GrahaRow {
    pub name: String,
    pub degree: String,
    pub sign: String,
    pub minutes: String,
    pub nakshatra: String,
    pub pada: String,
    pub retrograde: bool,
}

#[derive(ruvi::Item)]
pub struct DegreeDay {
    pub day: String,
    pub weekday: String,
    /// Of this row, if each day has its own.
    pub time: String,
    pub today: bool,
    #[ruvi(max = 9)]
    pub places: Vec<DegreePlace>,
    on: Date,
}

#[derive(ruvi::Item)]
pub struct GrahaName {
    pub name: String,
}

#[derive(ruvi::Item)]
pub struct Entry {
    pub what: String,
    pub when: String,
}

/// A day of the half month as the printed patros have it.
#[derive(ruvi::Item)]
pub struct PatroDay {
    pub day: String,
    pub date: String,
    pub sunday: bool,
    pub today: bool,
    /// Tithi, nakshatra, yoga, karana, the Moon and the Sun.
    #[ruvi(max = 6)]
    pub cells: Vec<PatroCell>,
    pub kept: String,
    pub major: bool,
    pub bhadra: String,
    on: Date,
}

#[derive(ruvi::Item)]
pub struct PatroCell {
    #[ruvi(max = 3)]
    pub parts: Vec<PatroPart>,
}

#[derive(ruvi::Item)]
pub struct PatroPart {
    pub name: String,
    pub end: String,
}

/// When a sign begins to rise.
#[derive(ruvi::Item)]
pub struct Lagna {
    pub sign: String,
    pub begins: String,
    /// At the moment that the page is for.
    pub rising: bool,
}

/// A house of the chart, with the number of its sign and who is in it.
#[derive(ruvi::Item)]
pub struct House {
    pub sign: String,
    pub grahas: String,
    pub x: f32,
    pub y: f32,
}

/// The middle of each house, from the lagna on, in parts of the chart.
const HOUSES: [(f32, f32); 12] = [
    (0.5, 0.25),
    (0.25, 0.1),
    (0.118, 0.25),
    (0.25, 0.5),
    (0.118, 0.75),
    (0.25, 0.9),
    (0.5, 0.75),
    (0.75, 0.9),
    (0.882, 0.75),
    (0.75, 0.5),
    (0.882, 0.25),
    (0.75, 0.1),
];

/// What the page shows.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Mode {
    #[default]
    Day,
    Month,
    /// The panchang of half a month.
    Book,
}

impl Mode {
    const ALL: [(Mode, &str); 3] = [(Mode::Day, "day"), (Mode::Month, "month"), (Mode::Book, "book")];

    pub fn name(self) -> &'static str {
        Mode::ALL[self as usize].1
    }

    pub fn named(name: &str) -> Mode {
        Mode::ALL.iter().find(|m| m.1 == name).map(|m| m.0).unwrap_or_default()
    }
}

/// The time of day the table is for.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum At {
    /// What the clock shows, also on other days.
    #[default]
    Now,
    Clock(Time),
    Sunrise,
    Sunset,
}

/// As in most Indian ephemerides.
const USUAL: At = At::Clock(Time::constant(5, 30, 0, 0));

/// In a word, for a line that `parse` reads again.
impl std::fmt::Display for At {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            At::Now => write!(f, "now"),
            At::Clock(time) => write!(f, "{time}"),
            At::Sunrise => write!(f, "sunrise"),
            At::Sunset => write!(f, "sunset"),
        }
    }
}

impl std::str::FromStr for At {
    type Err = jiff::Error;

    fn from_str(text: &str) -> Result<At, jiff::Error> {
        match text {
            "now" => Ok(At::Now),
            "sunrise" => Ok(At::Sunrise),
            "sunset" => Ok(At::Sunset),
            time => time.parse().map(At::Clock),
        }
    }
}

#[derive(ruvi::Store)]
pub struct Degrees {
    pub title: String,
    pub monthly: bool,
    pub book: bool,
    /// As typed. While it makes no sense, the last one that did counts.
    pub time: String,
    pub at_now: bool,
    pub at_sunrise: bool,
    pub at_sunset: bool,
    #[ruvi(max = 9)]
    pub rows: Vec<GrahaRow>,
    #[ruvi(max = 9)]
    pub names: Vec<GrahaName>,
    /// The days of the month.
    #[ruvi(max = 31)]
    pub days: Vec<DegreeDay>,
    /// All but the Moon's, which the day page has.
    #[ruvi(max = 16)]
    pub entries: Vec<Entry>,

    #[ruvi(max = 6)]
    pub columns: Vec<GrahaName>,
    #[ruvi(max = 20)]
    pub patro: Vec<PatroDay>,
    /// Of one day, and the chart of its moment; none near the poles.
    #[ruvi(max = 12)]
    pub lagnas: Vec<Lagna>,
    #[ruvi(max = 12)]
    pub houses: Vec<House>,

    /// The day, or any of the month.
    on: Date,
    at: At,
    mode: Mode,
    voice: Voice,
}

/// Within its sign: whole degrees, then minutes and seconds.
fn split(longitude: f64) -> (String, String) {
    let seconds = (longitude * 3600.0) as u32 % (30 * 3600);
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    (format!("{:02}°", minutes / 60), format!("{:02}′ {seconds:02}″", minutes % 60))
}

fn sign(g: &Graha) -> u32 {
    (g.longitude / 30.0) as u32 % 12
}

impl Degrees {
    pub fn open(&mut self, voice: &Voice) {
        self.voice = voice.clone();
        self.set(self.at);
    }

    /// The day it is at, the time, and what it shows.
    /// Now is told by the clock, so that it can be drawn later.
    pub fn state(&self) -> (Date, At, Mode) {
        let at = if self.at == At::Now { self.clock_now() } else { self.at };
        (self.on, at, self.mode)
    }

    /// Where, at what time and how it opens next.
    pub fn go_to(&mut self, on: Date) {
        self.on = super::in_range(on);
    }

    pub fn go_at(&mut self, at: At, mode: Mode) {
        (self.at, self.mode) = (at, mode);
    }

    pub fn step(&mut self, by: i32) {
        if self.mode == Mode::Book {
            // The day before this half month, or after it.
            let edge = if by < 0 { self.patro.first() } else { self.patro.last() };
            let on = edge.map_or(self.on, |d| d.on);
            self.go_to(on.saturating_add(jiff::Span::new().days(by.signum())));
            self.set(self.at);
            return;
        }
        let span = if self.mode == Mode::Month { jiff::Span::new().months(by) } else { jiff::Span::new().days(by) };
        self.go_to(self.on.saturating_add(span));
        self.set(self.at);
    }

    pub fn show_day(&mut self) {
        self.mode = Mode::Day;
        self.set(self.at);
    }

    pub fn show_month(&mut self) {
        self.mode = Mode::Month;
        self.set(if self.at == At::Now { USUAL } else { self.at });
    }

    pub fn show_book(&mut self) {
        self.mode = Mode::Book;
        self.set(self.at);
    }

    /// A day of the month's table.
    pub fn pick(&mut self, index: usize) {
        if let Some(day) = self.days.get(index) {
            self.go_to(day.on);
            self.show_day();
        }
    }

    pub fn set_now(&mut self) {
        self.go_to(self.voice.today());
        self.set(At::Now);
    }

    pub fn set_sunrise(&mut self) {
        self.set(At::Sunrise);
    }

    pub fn set_sunset(&mut self) {
        self.set(At::Sunset);
    }

    /// The time in the box was changed.
    pub fn typed(&mut self) {
        // From here on the clock no longer writes in the box.
        if self.at == At::Now {
            self.at = self.clock_now();
        }
        if let Some(at) = typed::time(&plain(&self.time)) {
            self.at = At::Clock(at);
        }
        self.fill();
    }

    /// The clock went on.
    pub fn tick(&mut self) {
        // Half a month is the same all day.
        if self.at == At::Now && self.mode != Mode::Book {
            self.set(self.at);
        }
    }

    fn set(&mut self, at: At) {
        self.at = at;
        let shown = self.mode != Mode::Month || matches!(at, At::Clock(_) | At::Now);
        self.time = if shown { self.voice.clock(self.moment(self.on)) } else { String::new() };
        self.fill();
    }

    fn clock_now(&self) -> At {
        At::Clock(self.voice.site.local(self.voice.now()).time())
    }

    /// The time of the table on this day, by the clock or the Sun of the
    /// chosen place.
    fn moment(&self, date: Date) -> f64 {
        let at = match self.at {
            At::Now => return self.moment_now(date),
            At::Clock(time) => time,
            At::Sunrise => return self.voice.site.sun(date).rise,
            At::Sunset => return self.voice.site.sun(date).set,
        };
        let there = date.to_datetime(at).to_zoned_datetime(self.voice.site.tz.clone());
        there.map_or(0.0, |z| z.timestamp().as_second() as f64)
    }

    fn moment_now(&self, date: Date) -> f64 {
        let now = self.voice.now();
        if date == self.voice.today() {
            return now;
        }
        let there = date.to_datetime(self.voice.site.local(now).time()).to_zoned_datetime(self.voice.site.tz.clone());
        there.map_or(now, |z| z.timestamp().as_second() as f64)
    }

    fn fill(&mut self) {
        (self.at_now, self.at_sunrise, self.at_sunset) =
            (self.at == At::Now, self.at == At::Sunrise, self.at == At::Sunset);
        (self.monthly, self.book) = (self.mode == Mode::Month, self.mode == Mode::Book);
        self.names = (0..9).map(|i| GrahaName { name: self.voice.name("grahas", i).into() }).collect();
        self.rows.clear();
        self.days.clear();
        self.entries.clear();
        self.patro.clear();
        self.lagnas.clear();
        self.houses.clear();
        match self.mode {
            Mode::Day => self.fill_day(),
            Mode::Month => self.fill_month(),
            Mode::Book => self.fill_book(),
        }
    }

    fn fill_day(&mut self) {
        let voice = &self.voice;
        self.title = title(voice, self.on);
        let row = |(i, g): (usize, &Graha)| {
            let (degree, minutes) = split(g.longitude);
            GrahaRow {
                name: voice.name("grahas", i).into(),
                degree: voice.digits(degree),
                sign: voice.sign(sign(g)).into(),
                minutes: voice.digits(minutes),
                nakshatra: voice.nakshatra((g.longitude * 27.0 / 360.0) as u32 % 27).into(),
                pada: voice.fill("pada", &[&((g.longitude * 108.0 / 360.0) as u32 % 4 + 1).to_string()]),
                retrograde: g.retrograde && i < 7,
            }
        };
        self.rows = grahas(self.moment(self.on)).iter().enumerate().map(row).collect();
        self.draw(self.moment(self.on));
    }

    fn fill_book(&mut self) {
        let voice = &self.voice;
        let one = jiff::Span::new().days(1);
        let at = |on: Date| {
            let rise = voice.site.sun(on).rise;
            (on, rise, Limb::Tithi.at(rise))
        };
        // Back to the first sunrise of this half, then on to its last.
        let mut first = at(self.on);
        let half = first.2 / 15;
        loop {
            let before = at(first.0.saturating_sub(one));
            if before.2 / 15 != half || before.0 == first.0 {
                break;
            }
            first = before;
        }
        let mut all = vec![first];
        while all.len() < 20 {
            let next = at(all[all.len() - 1].0.saturating_add(one));
            if next.2 / 15 != half {
                break;
            }
            all.push(next);
        }
        let last = all[all.len() - 1];
        let month = Month::of(Limb::Tithi.span(first.1));
        let dates = format!("{} – {} {}", voice.day_month(first.0), voice.day_month(last.0), voice.digits(last.0.year()));
        self.title = format!("{}  ·  {dates}", voice.half_month(month, first.2));
        let days: Vec<Date> = all.iter().map(|d| d.0).collect();
        self.fill_patro(&days);
    }

    /// What each of these days has, and until when.
    fn fill_patro(&mut self, days: &[Date]) {
        let voice = &self.voice;
        let site = &voice.site;
        let (Some(&first), Some(&last)) = (days.first(), days.last()) else {
            return;
        };
        let today = voice.today();
        let name = |name: &str| GrahaName { name: name.into() };
        self.columns = (0..4).map(|i| name(voice.name("limbs", i))).chain([1, 0].map(|i| name(voice.name("grahas", i)))).collect();
        let all = kept(first, last, site);
        let row = |&on: &Date| {
            let day = Day::new(on, site);
            let rise = day.sun.rise;
            // Those that end that day, or else the one that lasts all of it.
            let cell = |spans: &[Span], most: usize, name: &dyn Fn(u32) -> &'static str| PatroCell {
                parts: spans
                    .iter()
                    .enumerate()
                    .filter(|(i, s)| *i == 0 || s.end < day.next_rise)
                    .take(most)
                    .map(|(_, s)| PatroPart {
                        name: name(s.index).into(),
                        end: voice.until(s.end, on),
                    })
                    .collect(),
            };
            let moon = &day.moon_sign;
            let next = moon.get(1).map(|s| format!("{} → {}", voice.clock_on(s.start, on), voice.sign(s.index)));
            let sun = |t: f64| if day.sun.real { voice.clock(t) } else { "—".into() };
            let part = |name: String, end: String| PatroCell { parts: vec![PatroPart { name, end }] };
            let marks: Vec<Kept> = all.iter().filter(|(d, _)| *d == on).map(|(_, k)| *k).collect();
            // From when, until when, or both, if it is all on that day.
            let shade = bhadra(rise, day.next_rise).map(|b| {
                let from = if b.start >= rise { voice.clock_on(b.start, on) + " " } else { String::new() };
                let to = if b.end <= day.next_rise { format!(" {}", voice.clock_on(b.end, on)) } else { String::new() };
                format!("{}{} {from}→{to}", voice.name("karanas", 6), voice.colon())
            });
            PatroDay {
                day: format!("{} {}", voice.digits(on.day()), voice.short_weekday(on)),
                date: voice.name("gregorian", on.month() as usize - 1).into(),
                sunday: day.weekday == 0,
                today: on == today,
                cells: vec![
                    cell(&day.tithi, 3, &|n| voice.tithi(n)),
                    cell(&day.nakshatra, 3, &|n| voice.nakshatra(n)),
                    cell(&day.yoga, 3, &|n| voice.name("yogas", n as usize)),
                    // Books have only that of the sunrise.
                    cell(&day.karana, 1, &|n| voice.name("karanas", names::karana(n))),
                    part(voice.sign(moon[0].index).into(), next.unwrap_or_default()),
                    part(format!("↑ {}", sun(day.sun.rise)), format!("↓ {}", sun(day.sun.set))),
                ],
                kept: marks.iter().map(|k| voice.kept(*k)).collect::<Vec<_>>().join("  ·  "),
                major: marks.iter().any(|k| k.is_major()),
                bhadra: shade.unwrap_or_default(),
                on,
            }
        };
        self.patro = days.iter().map(row).collect();
    }

    /// The chart of a moment, and the lagnas of its day.
    fn draw(&mut self, t: f64) {
        let voice = &self.voice;
        let Some(rising) = lagna(voice.site.lat, voice.site.lon, t) else {
            return;
        };
        let first = (rising / 30.0) as u32 % 12;
        let all = grahas(t);
        let house = |(i, (x, y)): (usize, &(f32, f32))| {
            let there = (first + i as u32) % 12;
            let who: Vec<_> = (0..9).filter(|g| sign(&all[*g]) == there).map(|g| voice.name("graha_short", g)).collect();
            // Of 308 pixels, with 72 by 60 for each house.
            House { sign: voice.digits(there + 1), grahas: who.join(" "), x: x * 308.0 - 36.0, y: y * 308.0 - 30.0 }
        };
        self.houses = HOUSES.iter().enumerate().map(house).collect();
        // The day begins at sunrise, in the middle of a lagna: its last one.
        let Some(starts) = lagna_starts(voice.site.lat, voice.site.lon, voice.site.sun(self.on).rise) else {
            return;
        };
        let mut order: Vec<u32> = (0..12).collect();
        order.sort_by(|a, b| starts[*a as usize].total_cmp(&starts[*b as usize]));
        let lagna = |n: u32| Lagna {
            sign: voice.sign(n).into(),
            begins: voice.clock_on(starts[n as usize], self.on),
            rising: n == first,
        };
        self.lagnas = order.into_iter().map(lagna).collect();
    }

    /// A day of the half month's table.
    pub fn date(&self, index: usize) -> Option<Date> {
        self.patro.get(index).map(|d| d.on)
    }

    fn fill_month(&mut self) {
        let voice = &self.voice;
        let month = self.on.first_of_month();
        self.title = voice.month_year(month);
        let (by_sun, today) = (self.at_sunrise || self.at_sunset, voice.today());
        let day = |n: i8| {
            let on = month.saturating_add(jiff::Span::new().days(i32::from(n) - 1));
            let t = self.moment(on);
            DegreeDay {
                time: if by_sun { voice.clock(t) } else { String::new() },
                day: voice.digits(n),
                weekday: voice.short_weekday(on).into(),
                today: on == today,
                places: places(voice, t),
                on,
            }
        };
        let days = (1..=month.days_in_month()).map(day).collect();
        let next = month.saturating_add(jiff::Span::new().months(1));
        let entry = |(t, i, to): (f64, usize, u32)| {
            let on = voice.site.local(t + 30.0).date();
            Entry {
                what: format!("{} → {}", voice.name("grahas", i), voice.sign(to)),
                when: format!("{}, {}", voice.day_month(on), voice.clock(t)),
            }
        };
        let entries = entries(voice.site.midnight(month), voice.site.midnight(next)).into_iter().map(entry).collect();
        (self.days, self.entries) = (days, entries);
    }
}

fn title(voice: &Voice, on: Date) -> String {
    format!("{} {}, {}", voice.day_month(on), voice.digits(on.year()), voice.short_weekday(on))
}

/// One row of a table.
fn places(voice: &Voice, t: f64) -> Vec<DegreePlace> {
    let place = |(i, g): (usize, &Graha)| {
        let (degree, minutes) = split(g.longitude);
        DegreePlace {
            // The seconds are on the day's own page.
            degree: voice.digits(format!("{degree}{}", minutes.split(' ').next().unwrap_or_default())),
            sign: voice.sign(sign(g)).into(),
            // The nodes always go backwards, so it says nothing of them.
            retrograde: g.retrograde && i < 7,
        }
    };
    grahas(t).iter().enumerate().map(place).collect()
}

/// When a graha enters a sign from `from` to `to`, which graha, and the sign;
/// without the Moon.
pub fn entries(from: f64, to: f64) -> Vec<(f64, usize, u32)> {
    let mut found = Vec::new();
    let (mut start, mut there) = (from, grahas(from));
    while start < to {
        let end = (start + 86_400.0).min(to);
        let then = grahas(end);
        for i in (0..9).filter(|i| *i != 1 && sign(&there[*i]) != sign(&then[*i])) {
            let old = sign(&there[i]);
            let (mut a, mut b) = (start, end);
            while b - a > 1.0 {
                let middle = (a + b) / 2.0;
                if sign(&grahas(middle)[i]) == old { a = middle } else { b = middle }
            }
            found.push((b, i, sign(&then[i])));
        }
        (start, there) = (end, then);
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}
