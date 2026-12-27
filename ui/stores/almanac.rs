//! Everything the window shows: the day that is open, what holds right now,
//! the month, and the settings.

use super::{Degrees, Mode, Muhurat, Year};
use crate::astro::{DAY, Limb, Span};
use crate::eclipse::{Eclipse, eclipses};
use crate::lang::{self, Lang, plain};
use crate::names;
use crate::panchang::{Choghadiya, Day, Kept, MAX_YEAR, MIN_YEAR, Slot, kept};
use crate::places::{Atlas, Place};
use crate::puja::{bhadra, pujas};
use crate::settings::{self, Settings};
use crate::voice::Voice;
use crate::{remind, share, typed};
use jiff::civil::Date;
use ruvi::theme::{self, Mode as Look};
use std::path::PathBuf;

/// How far ahead to look for festivals.
const AHEAD: i32 = 45;

/// The most places a list shows; typing finds the rest.
const PLACES: usize = 500;

/// One of the five limbs, with all it goes through that day.
#[derive(ruvi::Item)]
pub struct LimbRow {
    pub label: String,
    #[ruvi(max = 4)]
    pub parts: Vec<Part>,
}

#[derive(ruvi::Item)]
pub struct Part {
    pub name: String,
    pub until: String,
    pub now: bool,
    pub over: bool,
}

/// A good time, or one to avoid.
#[derive(ruvi::Item)]
pub struct Timing {
    pub name: String,
    pub time: String,
    pub good: bool,
    pub now: bool,
}

/// When something is done for a fast or festival.
#[derive(ruvi::Item)]
pub struct PujaRow {
    pub name: String,
    pub time: String,
    pub now: bool,
}

#[derive(ruvi::Item)]
pub struct Piece {
    pub name: String,
    pub start: String,
    /// 1 good, 0 fine, -1 to avoid.
    pub worth: i32,
    pub now: bool,
}

#[derive(ruvi::Item)]
pub struct Tab {
    pub name: String,
    pub open: bool,
}

/// The pages, in the order of the tabs.
const PAGES: [&str; 5] = ["day", "month", "year", "muhurat", "degrees"];

/// Ways to save a page.
#[derive(Clone, Copy, PartialEq, Default)]
enum Form {
    #[default]
    Picture,
    Pdf,
    Calendar,
}

#[derive(ruvi::Item)]
pub struct Coming {
    pub name: String,
    pub date: String,
    pub left: String,
    pub major: bool,
    on: Date,
}

#[derive(ruvi::Item)]
pub struct Week {
    #[ruvi(max = 7)]
    pub days: Vec<Cell>,
}

#[derive(ruvi::Item)]
pub struct Cell {
    /// Empty before the 1st and after the last.
    pub day: String,
    /// That of the sunrise, and when it ends.
    pub tithi: String,
    pub until: String,
    /// One that begins and ends before the next sunrise, so that no day has
    /// its name; empty if there is none.
    pub skipped: String,
    /// Ekadashi, Purnima or Amavasya.
    pub special: bool,
    /// The Moon's picture, 0 to 29.
    pub phase: u32,
    pub weekday: String,
    pub note: String,
    pub major: bool,
    pub today: bool,
    pub open: bool,
    pub sunday: bool,
    number: i8,
}

#[derive(ruvi::Item)]
pub struct Choice {
    pub name: String,
    pub area: String,
    pub chosen: bool,
    lat: f64,
    lon: f64,
    zone: String,
}

#[derive(ruvi::Item)]
pub struct Country {
    pub name: String,
    pub chosen: bool,
}

#[derive(ruvi::Item)]
pub struct Weekday {
    pub name: String,
}

#[derive(ruvi::Item)]
pub struct Language {
    /// In its own script.
    pub name: String,
    pub chosen: bool,
    code: &'static str,
}

/// A festival or fast of a day.
#[derive(ruvi::Item)]
pub struct KeptRow {
    pub name: String,
    pub major: bool,
}

/// A day in short, for the dialog that a click on one opens, on any page.
#[derive(ruvi::Store)]
pub struct Glance {
    pub open: bool,
    pub date: String,
    pub lunar: String,
    pub phase: u32,
    /// All five limbs: also the vara, which the day's page has as its weekday.
    #[ruvi(max = 5)]
    pub limbs: Vec<LimbRow>,
    /// What it is good for and when, if a good day was clicked.
    pub good: String,
    pub good_time: String,
    /// An eclipse that touches the day, with its times if it can be seen.
    pub eclipse: String,
    pub eclipse_time: String,
    pub sutak: String,
    #[ruvi(max = 6)]
    pub kept: Vec<KeptRow>,
    #[ruvi(max = 6)]
    pub pujas: Vec<PujaRow>,
    pub sunrise: String,
    pub sunset: String,
    pub rahu_name: String,
    pub rahu: String,
    on: Date,
}

/// Dark, light, or as the system is.
#[derive(ruvi::Item)]
pub struct LookChoice {
    pub name: String,
    pub chosen: bool,
}

/// In the order of the list `looks` in `lang/`.
const LOOKS: [Look; 3] = [Look::Auto, Look::Light, Look::Dark];

/// The fixed words of the window, in the chosen language.
#[derive(ruvi::Store)]
pub struct Words {
    pub day: String,
    pub month: String,
    pub go_to_today: String,
    pub this_month: String,
    pub coming: String,
    pub panchang: String,
    pub sun_and_moon: String,
    pub sunrise: String,
    pub sunset: String,
    pub moonrise: String,
    pub moonset: String,
    pub good_and_bad: String,
    pub choghadiya: String,
    pub daytime: String,
    pub night: String,
    pub choose_place: String,
    pub place_hint: String,
    pub no_place: String,
    pub settings: String,
    pub country: String,
    pub latitude: String,
    pub longitude: String,
    pub use_point: String,
    pub bad_point: String,
    pub language: String,
    pub clock: String,
    pub months_end: String,
    pub full_moon: String,
    pub new_moon: String,
    pub done: String,
    pub year: String,
    pub muhurat: String,
    pub reminders: String,
    pub remind_fasts: String,
    pub remind_rahu: String,
    pub numbers: String,
    pub off: String,
    pub on: String,
    pub find_festival: String,
    pub nothing_found: String,
    pub share: String,
    pub picture: String,
    pub pdf: String,
    pub calendar: String,
    pub calendar_hint: String,
    pub no_good_days: String,
    pub closed: String,
    pub ask_priest: String,
    pub event_date: String,
    pub eclipses: String,
    pub not_seen: String,
    pub degrees: String,
    pub new_rashi: String,
    pub retrograde: String,
    pub now: String,
    pub pujas: String,
    pub go_to_date: String,
    pub look: String,
    pub whole_day: String,
    pub earlier: String,
    pub lagna_times: String,
    pub kundali: String,
}

/// The same time on both clocks.
#[derive(ruvi::Item)]
pub struct ClockNames {
    pub twelve: String,
    pub day: String,
}

#[derive(ruvi::Store)]
pub struct Almanac {
    #[ruvi(default = "day")]
    pub page: String,
    #[ruvi(max = 6)]
    pub tabs: Vec<Tab>,
    pub year: Year,
    pub muhurat: Muhurat,
    pub degrees: Degrees,

    /// Drawn for a picture or a PDF: without the buttons.
    pub printing: bool,
    pub sharing: bool,
    pub busy: bool,
    /// What came of it.
    pub saved: String,

    pub choosing: bool,
    pub settings_open: bool,
    pub search: String,
    /// Virtual: only what is in view costs anything.
    pub choices: Vec<Choice>,
    pub country: String,
    /// The list shows countries, to pick one.
    pub picking_country: bool,
    pub countries: Vec<Country>,
    pub latitude: String,
    pub longitude: String,
    pub bad_point: bool,

    pub glance: Glance,
    /// The dialog to go to any day: what is typed, and a month to pick from.
    pub dating: bool,
    pub typed_date: String,
    pub bad_date: bool,
    pub dates_title: String,
    #[ruvi(max = 6)]
    pub dates: Vec<Week>,

    #[ruvi(max = 3)]
    pub looks: Vec<LookChoice>,
    pub words: Words,
    #[ruvi(max = 14)]
    pub languages: Vec<Language>,
    #[ruvi(max = 7)]
    pub week_names: Vec<Weekday>,
    pub clock_24: bool,
    pub amanta: bool,
    pub own_digits: bool,
    /// Whether the language has digits of its own, and one, two, three in them.
    pub has_digits: bool,
    pub one_two_three: String,
    pub clock_names: ClockNames,
    pub remind_fasts: bool,
    pub remind_rahu: bool,
    pub can_remind: bool,
    pub place: String,

    pub is_today: bool,
    pub day_number: String,
    pub month_year: String,
    pub weekday: String,
    pub lunar: String,
    pub tithi: String,
    pub era: String,
    /// The Moon's picture, 0 to 29.
    pub phase: u32,

    /// What holds at this moment.
    pub now_time: String,
    pub now_name: String,
    pub now_note: String,
    pub now_worth: i32,

    pub sunrise: String,
    pub sunset: String,
    pub moonrise: String,
    pub moonset: String,
    pub signs: String,
    #[ruvi(max = 5)]
    pub limbs: Vec<LimbRow>,
    #[ruvi(max = 6)]
    pub timings: Vec<Timing>,
    /// When the day's fasts are broken and its pujas held.
    #[ruvi(max = 6)]
    pub pujas: Vec<PujaRow>,
    /// The eclipse of the day, or whose sutak touches it; empty if there is
    /// none. It has no times if it can't be seen.
    pub eclipse: String,
    #[ruvi(max = 4)]
    pub eclipse_times: Vec<Timing>,
    #[ruvi(max = 8)]
    pub day_parts: Vec<Piece>,
    #[ruvi(max = 8)]
    pub night_parts: Vec<Piece>,
    #[ruvi(max = 7)]
    pub coming: Vec<Coming>,

    pub grid_title: String,
    pub grid_lunar: String,
    #[ruvi(max = 6)]
    pub weeks: Vec<Week>,

    voice: Voice,
    /// Only while a place is being chosen.
    atlas: Option<Atlas>,
    file: Option<PathBuf>,
    form: Form,
    #[ruvi(skip)]
    chosen: ruvi::Background<Vec<PathBuf>>,
    #[ruvi(skip)]
    work: ruvi::Background<Result<String, String>>,
    shown: Date,
    grid: Date,
    /// The month in the dialog to go to a day.
    dates_of: Date,
    held: Vec<(String, Slot, bool)>,
    bhadra: Option<Slot>,
    day: Option<Day>,
    /// Of the day that is shown, and of today.
    shadow: Option<Eclipse>,
    /// The day the clock is in, from sunrise to sunrise.
    current: Option<Day>,
}

/// Takes each word from the line of the same name.
macro_rules! fill_words {
    ($words:expr, $voice:expr, $($key:ident)*) => {
        $($words.$key = $voice.word(stringify!($key));)*
    };
}

impl Almanac {
    pub fn init(&mut self) {
        self.file = settings::file();
        let chosen = self.file.as_deref().map(Settings::load).unwrap_or_default();
        self.apply(Voice::new(chosen, None));
        self.today();
    }

    /// Settings and a moment of a test's own; nothing is saved.
    pub fn hold(&mut self, settings: Settings, at: f64) {
        self.file = None;
        self.apply(Voice::new(settings, Some(at)));
        self.today();
    }

    /// Starts the reminders again if they are on.
    pub fn start_reminders(&self) {
        if let Some(file) = &self.file
            && let Err(e) = remind::arrange(&self.voice.set, file)
        {
            eprintln!("could not arrange the reminders: {e}");
        }
    }

    // Moving about.

    pub fn today(&mut self) {
        self.show(self.voice.today());
    }

    pub fn step(&mut self, days: i32) {
        self.show(self.shown.saturating_add(jiff::Span::new().days(days)));
    }

    /// Left and right: a day, a month or a year, whatever the page shows.
    pub fn turn(&mut self, by: i32) {
        match self.page.as_str() {
            "day" => self.step(by),
            "month" => self.step_month(by),
            "year" => self.year.step(by),
            "muhurat" => self.muhurat.step(by),
            "degrees" => self.degrees.step(by),
            _ => {}
        }
    }

    /// Opens a page at the day that is shown.
    pub fn open(&mut self, tab: usize) {
        self.glance.open = false;
        self.page = PAGES.get(tab).copied().unwrap_or("day").into();
        self.grid = self.shown;
        self.year.go_to(self.shown.year());
        self.muhurat.go_to(self.shown);
        self.degrees.go_to(self.shown);
        self.refresh();
    }

    /// Fills the page that is open again, where it is.
    fn refresh(&mut self) {
        let tab = |name: &&str| Tab { name: self.voice.name(name, 0).into(), open: *name == self.page };
        self.tabs = PAGES.iter().map(tab).collect();
        match self.page.as_str() {
            "month" => self.show_month(self.grid),
            "year" => self.year.open(&self.voice, self.year.year()),
            "muhurat" => {
                let (from, purpose) = self.muhurat.state();
                self.muhurat.open(&self.voice, from, purpose);
            }
            "degrees" => self.degrees.open(&self.voice),
            _ => {}
        }
    }

    pub fn pick_year(&mut self, month: usize, day: usize) {
        if let Some(date) = self.year.date(month, day) {
            self.glance_at(date);
        }
    }

    /// A day of the half month's table.
    pub fn pick_patro(&mut self, index: usize) {
        if let Some(date) = self.degrees.date(index) {
            self.glance_at(date);
        }
    }

    pub fn pick_next(&mut self) {
        if let Some(date) = self.year.next() {
            self.glance_at(date);
        }
    }

    pub fn pick_eclipse(&mut self, index: usize) {
        if let Some(date) = self.year.eclipse_date(index) {
            self.glance_at(date);
        }
    }

    pub fn pick_good(&mut self, index: usize) {
        if let Some(date) = self.muhurat.date(index) {
            self.glance_at(date);
            (self.glance.good, self.glance.good_time) = self.muhurat.about(index);
        }
    }

    fn see(&mut self, date: Date) {
        self.show(date);
        self.open(0);
    }

    pub fn step_month(&mut self, months: i32) {
        self.show_month(self.grid.saturating_add(jiff::Span::new().months(months)));
    }

    pub fn open_day(&mut self) {
        self.open(0);
    }

    pub fn open_month(&mut self) {
        self.open(1);
    }

    pub fn this_month(&mut self) {
        self.show_month(self.voice.today());
    }

    pub fn pick(&mut self, week: usize, day: usize) {
        let Some(cell) = self.weeks.get(week).and_then(|w| w.days.get(day)) else {
            return;
        };
        if let Ok(date) = Date::new(self.grid.year(), self.grid.month(), cell.number) {
            self.glance_at(date);
        }
    }

    // A day in short.

    fn glance_at(&mut self, date: Date) {
        let date = in_range(date);
        let voice = &self.voice;
        let day = Day::new(date, &voice.site);
        let all = kept(date.saturating_sub(jiff::Span::new().days(1)), date, &voice.site);
        let live = date == voice.today();
        let first = day.tithi[0].index;
        let sun = |t: f64| if day.sun.real { voice.clock(t) } else { "—".into() };
        let mut limbs = limb_rows(&day, voice, live);
        let vara = Part { name: voice.weekday(date).into(), until: String::new(), now: false, over: false };
        limbs.insert(1, LimbRow { label: voice.name("limbs", 4).into(), parts: vec![vara] });
        let shadow = eclipse_of(date, voice);
        let sutak = |s| format!("{}{} {}", voice.name("grahan_times", 2), voice.colon(), voice.slot_on(s, date));
        self.glance = Glance {
            open: true,
            date: format!("{} {}", voice.digits(date.day()), voice.month_year(date)),
            lunar: voice.half_month(day.month, first),
            phase: first,
            limbs,
            good: String::new(),
            good_time: String::new(),
            eclipse: shadow.map(|e| voice.eclipse(&e)).unwrap_or_default(),
            eclipse_time: shadow.and_then(|e| e.seen).map(|s| voice.slot_on(s.slot, date)).unwrap_or_default(),
            sutak: shadow.and_then(|e| e.kept()).map(sutak).unwrap_or_default(),
            kept: all
                .iter()
                .filter(|(on, k)| *on == date && !matches!(k, Kept::Eclipse(_)))
                .take(6)
                .map(|(_, k)| KeptRow { name: voice.kept(*k), major: k.is_major() })
                .collect(),
            pujas: held(&all, date, voice).iter().take(6).map(|p| puja_row(p, date, voice, live)).collect(),
            sunrise: sun(day.sun.rise),
            sunset: sun(day.sun.set),
            rahu_name: voice.name("timings", 2).into(),
            rahu: voice.slot(day.rahu),
            on: date,
        };
    }

    /// The day after or before, with its month behind it.
    pub fn glance_on(&mut self, days: i32) {
        let date = in_range(self.glance.on.saturating_add(jiff::Span::new().days(days)));
        if self.page == "month" && date.first_of_month() != self.grid {
            self.show_month(date);
        }
        self.glance_at(date);
    }

    pub fn close_glance(&mut self) {
        self.glance.open = false;
    }

    pub fn open_glance(&mut self) {
        self.see(self.glance.on);
    }

    // Going to any day.

    pub fn choose_date(&mut self) {
        self.typed_date.clear();
        self.bad_date = false;
        self.show_dates(self.shown);
        self.dating = true;
        ruvi::focus("almanac.typed_date");
    }

    pub fn close_dates(&mut self) {
        self.dating = false;
    }

    pub fn step_dates(&mut self, months: i32) {
        self.show_dates(self.dates_of.saturating_add(jiff::Span::new().months(months)));
    }

    /// Follows what is typed as soon as it is a whole date.
    pub fn read_date(&mut self) {
        self.bad_date = false;
        if let Some(date) = typed::date(&plain(&self.typed_date)) {
            self.show_dates(date);
        }
    }

    pub fn go_to_typed(&mut self) {
        match typed::date(&plain(&self.typed_date)) {
            Some(date) => self.go_to(date),
            None => self.bad_date = true,
        }
    }

    pub fn pick_date(&mut self, week: usize, day: usize) {
        let cell = self.dates.get(week).and_then(|w| w.days.get(day));
        let date = cell.and_then(|c| Date::new(self.dates_of.year(), self.dates_of.month(), c.number).ok());
        if let Some(date) = date {
            self.go_to(date);
        }
    }

    pub fn go_to_now(&mut self) {
        self.go_to(self.voice.today());
    }

    fn go_to(&mut self, date: Date) {
        self.close_dates();
        self.see(date);
    }

    fn show_dates(&mut self, date: Date) {
        let voice = &self.voice;
        self.dates_of = in_range(date).first_of_month();
        let first = self.dates_of;
        let today = voice.today();
        let mut cells = vec![Cell::default(); first.weekday().to_sunday_zero_offset() as usize];
        for n in 1..=first.last_of_month().day() {
            let on = first.saturating_add(jiff::Span::new().days(n - 1));
            cells.push(Cell {
                day: voice.digits(n),
                today: on == today,
                open: on == self.shown,
                sunday: cells.len() % 7 == 0,
                number: n,
                ..Cell::default()
            });
        }
        cells.resize(cells.len().next_multiple_of(7), Cell::default());
        self.dates_title = voice.month_year(first);
        self.dates = cells.chunks(7).map(|days| Week { days: days.to_vec() }).collect();
    }

    pub fn pick_coming(&mut self, index: usize) {
        if let Some(c) = self.coming.get(index) {
            self.glance_at(c.on);
        }
    }

    // Settings.

    pub fn choose_place(&mut self) {
        let (lat, lon) = (self.voice.set.lat, self.voice.set.lon);
        self.atlas = Atlas::open(lat, lon);
        self.country = self.atlas.as_ref().map(|a| a.country.clone()).unwrap_or_default();
        (self.latitude, self.longitude) = (self.voice.digits(lat), self.voice.digits(lon));
        self.bad_point = false;
        self.picking_country = false;
        self.choosing = true;
        self.search_anew();
    }

    pub fn close_places(&mut self) {
        self.choosing = false;
        self.choices.clear();
        self.countries.clear();
        self.atlas = None;
    }

    fn search_anew(&mut self) {
        self.search.clear();
        self.find();
        ruvi::focus("almanac.search");
    }

    pub fn turn_to_countries(&mut self) {
        self.picking_country = !self.picking_country;
        self.search_anew();
    }

    pub fn pick_country(&mut self, index: usize) {
        if let Some(c) = self.countries.get(index) {
            self.country = c.name.clone();
            self.atlas = self.atlas.take().map(|a| a.at(&self.country));
            self.picking_country = false;
            self.search_anew();
        }
    }

    /// Fills the list with the countries or places that match.
    pub fn find(&mut self) {
        let Some(atlas) = &self.atlas else {
            return;
        };
        if self.picking_country {
            let country = |name| Country { chosen: name == self.country, name };
            self.countries = atlas.countries(&self.search).into_iter().map(country).collect();
            return;
        }
        let typed = plain(&self.search);
        let mut parts = typed.split(',');
        let found = match (parts.next().and_then(degrees), parts.next().and_then(degrees), parts.next()) {
            (Some(lat), Some(lon), None) if settings::valid(lat, lon) => self.point(lat, lon).into_iter().collect(),
            _ => atlas.find(&self.search, PLACES),
        };
        let here = (self.voice.set.lat, self.voice.set.lon);
        self.choices = found
            .into_iter()
            .map(|p| Choice {
                chosen: here == (p.lat, p.lon),
                name: self.place_name(&p.name),
                area: p.area,
                lat: p.lat,
                lon: p.lon,
                zone: p.zone,
            })
            .collect();
    }

    /// A point is named by its numbers, which are shown in the user's digits.
    fn place_name(&self, name: &str) -> String {
        if name.starts_with(|c: char| c == '-' || c.is_ascii_digit()) { self.voice.digits(name) } else { name.into() }
    }

    /// A point of the user's own, on the clock of the town nearest to it.
    fn point(&self, lat: f64, lon: f64) -> Option<Place> {
        let near = self.atlas.as_ref()?.nearest(lat, lon)?;
        Some(Place {
            name: format!("{lat}, {lon}"),
            area: self.voice.lang.fill("near", &[&format!("{}, {}", near.name, near.area)]),
            lat,
            lon,
            zone: near.zone,
        })
    }

    /// The latitude and longitude typed in their own boxes.
    pub fn choose_point(&mut self) {
        let typed = (degrees(&self.latitude), degrees(&self.longitude));
        let point = match typed {
            (Some(lat), Some(lon)) if settings::valid(lat, lon) => self.point(lat, lon),
            _ => None,
        };
        self.bad_point = point.is_none();
        if let Some(p) = point {
            self.move_to(p);
        }
    }

    pub fn choose(&mut self, index: usize) {
        if let Some(c) = self.choices.get(index) {
            self.move_to(Place {
                name: plain(&c.name),
                area: c.area.clone(),
                lat: c.lat,
                lon: c.lon,
                zone: c.zone.clone(),
            });
        }
    }

    /// Enter in the search box.
    pub fn choose_first(&mut self) {
        if self.picking_country { self.pick_country(0) } else { self.choose(0) }
    }

    fn move_to(&mut self, place: Place) {
        self.close_places();
        let was_today = self.is_today;
        self.edit(|s| (s.place, s.lat, s.lon, s.zone) = (place.name, place.lat, place.lon, place.zone));
        if was_today {
            self.today();
        }
    }

    /// Its readers' usual way to end the months comes with it.
    pub fn pick_language(&mut self, index: usize) {
        let Some(code) = self.languages.get(index).map(|l| l.code) else {
            return;
        };
        self.edit(|s| {
            s.lang = code;
            let lang = Lang::new(code);
            s.amanta = lang.amanta.unwrap_or(s.amanta);
            s.own_digits = lang.own_digits();
        });
    }

    pub fn set_clock(&mut self, on: bool) {
        self.edit(|s| s.clock_24 = on);
    }

    pub fn set_amanta(&mut self, on: bool) {
        self.edit(|s| s.amanta = on);
    }

    pub fn pick_look(&mut self, index: usize) {
        if let Some(look) = LOOKS.get(index) {
            self.edit(|s| s.look = *look);
        }
    }

    pub fn set_digits(&mut self, on: bool) {
        self.edit(|s| s.own_digits = on);
    }

    pub fn set_remind_fasts(&mut self, on: bool) {
        self.edit(|s| s.remind_fasts = on);
        self.start_reminders();
    }

    pub fn set_remind_rahu(&mut self, on: bool) {
        self.edit(|s| s.remind_rahu = on);
        self.start_reminders();
    }

    fn edit(&mut self, f: impl FnOnce(&mut Settings)) {
        let mut set = self.voice.set.clone();
        f(&mut set);
        if let Some(file) = &self.file
            && let Err(e) = set.save(file)
        {
            eprintln!("could not save {}: {e}", file.display());
        }
        self.apply(Voice::new(set, self.voice.still));
        self.show(self.shown);
    }

    fn apply(&mut self, voice: Voice) {
        self.speak(&voice);
        self.clock_24 = voice.set.clock_24;
        self.amanta = voice.set.amanta;
        self.own_digits = voice.set.own_digits;
        self.remind_fasts = voice.set.remind_fasts;
        self.remind_rahu = voice.set.remind_rahu;
        self.can_remind = remind::POSSIBLE;
        theme::set(voice.set.look);
        self.voice = voice;
        self.place = self.place_name(&self.voice.set.place);
        self.current = None;
    }

    fn speak(&mut self, voice: &Voice) {
        fill_words!(self.words, voice,
            day month go_to_today this_month coming panchang sun_and_moon sunrise sunset
            moonrise moonset good_and_bad choghadiya daytime night choose_place place_hint
            no_place country latitude longitude use_point bad_point settings language clock
            months_end full_moon new_moon done
            year muhurat reminders remind_fasts remind_rahu numbers off on
            find_festival nothing_found share picture pdf calendar calendar_hint
            no_good_days closed ask_priest event_date
            eclipses not_seen degrees new_rashi retrograde now
            pujas go_to_date look whole_day earlier lagna_times kundali);
        let look = |(i, l): (usize, &Look)| LookChoice { name: voice.name("looks", i).into(), chosen: *l == voice.set.look };
        self.looks = LOOKS.iter().enumerate().map(look).collect();
        self.languages = lang::codes()
            .map(|code| Language {
                name: Lang::new(code).word("name").into(),
                chosen: code == voice.lang.code,
                code,
            })
            .collect();
        let weekday = |i| Weekday { name: voice.name("short_weekdays", i).into() };
        self.week_names = (0..7).map(weekday).collect();
        self.has_digits = voice.lang.has_digits();
        self.one_two_three = voice.lang.digits("123");
        self.clock_names = ClockNames { twelve: voice.digits("1:30 PM"), day: voice.digits("13:30") };
    }

    // Saving a page.

    pub fn share_picture(&mut self) {
        self.ask(Form::Picture);
    }

    pub fn share_pdf(&mut self) {
        self.ask(Form::Pdf);
    }

    pub fn share_calendar(&mut self) {
        self.ask(Form::Calendar);
    }

    pub fn open_sharing(&mut self) {
        self.saved.clear();
        self.sharing = true;
    }

    fn ask(&mut self, form: Form) {
        if self.busy {
            return;
        }
        self.form = form;
        self.saved.clear();
        let what = match self.page.as_str() {
            "day" => self.shown.to_string(),
            "month" => self.grid.strftime("%Y-%m").to_string(),
            "year" => self.year.year().to_string(),
            "degrees" => {
                let (on, _, mode) = self.degrees.state();
                match mode {
                    Mode::Day => on.strftime("degrees-%Y-%m-%d"),
                    Mode::Month => on.strftime("degrees-%Y-%m"),
                    Mode::Book => on.strftime("panchang-%Y-%m-%d"),
                }
                .to_string()
            },
            page => page.into(),
        };
        let what = if form == Form::Calendar { self.calendar_year().to_string() } else { what };
        let (kind, end) = match form {
            Form::Picture => (&self.words.picture, "png"),
            Form::Pdf => (&self.words.pdf, "pdf"),
            Form::Calendar => (&self.words.calendar, "ics"),
        };
        ruvi::Files::new()
            .title(self.words.share.as_str())
            .name(format!("panchang-{what}.{end}"))
            .filter(kind.as_str(), &[end])
            .save(&self.chosen);
    }

    /// The year whose festivals go in the calendar file.
    fn calendar_year(&self) -> i16 {
        if self.page == "year" { self.year.year() } else { self.shown.year() }
    }

    pub fn on_background(&mut self) {
        while let Some(files) = self.chosen.take() {
            if let Some(file) = files.into_iter().next() {
                self.write(file);
            }
        }
        while let Some(done) = self.work.take() {
            self.busy = false;
            self.saved = match done {
                Ok(file) => self.voice.lang.fill("saved", &[&file]),
                Err(error) => self.voice.lang.fill("not_saved", &[&error]),
            };
        }
    }

    /// On a thread of its own: drawing takes a second or so.
    fn write(&mut self, file: PathBuf) {
        let (form, voice, view) = (self.form, self.voice.clone(), self.view());
        let end = match form {
            Form::Picture => "png",
            Form::Pdf => "pdf",
            Form::Calendar => "ics",
        };
        // Some dialogs leave out the ending; not over a file they didn't ask about.
        let whole = file.with_extension(end);
        let file = if file.extension().is_none() && !whole.exists() { whole } else { file };
        let year = self.calendar_year();
        // The copy of the app that draws the page reads the settings itself.
        let settled = self.file.is_some();
        self.busy = true;
        self.work.run(move || {
            let done = match form {
                Form::Calendar => {
                    let name = format!("{} – {}", voice.word("panchang"), voice.set.place);
                    std::fs::write(&file, share::calendar(&name, &Year::list(&voice, year), voice.now()))
                }
                _ if !settled => Err(std::io::Error::other("there are no settings to draw it by")),
                _ => std::env::current_exe().and_then(|app| share::save_page(&app, &view, form == Form::Pdf, &file)),
            };
            done.map(|()| file.display().to_string()).map_err(|e| e.to_string())
        });
    }

    /// The open page in a line, for `print`.
    fn view(&self) -> String {
        let (from, purpose) = self.muhurat.state();
        let (on, at, mode) = self.degrees.state();
        let mode = mode.name();
        format!("{} {} {} {} {from} {purpose} {on} {at} {mode}", self.page, self.shown, self.grid, self.year.year())
    }

    /// Shows what `view` said, as it is to be drawn.
    pub fn print(&mut self, view: &str) {
        self.printing = true;
        self.year.plain = true;
        // Paper is white.
        theme::set(Look::Light);
        let parts: Vec<&str> = view.split(' ').collect();
        let &[page, shown, grid, year, from, purpose, on, at, mode] = parts.as_slice() else {
            return;
        };
        let date = |text: &str| text.parse().unwrap_or(self.shown);
        let (shown, grid, from) = (date(shown), date(grid), date(from));
        self.page = page.into();
        self.degrees.go_to(date(on));
        self.degrees.go_at(at.parse().unwrap_or_default(), Mode::named(mode));
        self.show(shown);
        match page {
            "month" => self.show_month(grid),
            "year" => self.year.open(&self.voice, year.parse().unwrap_or(shown.year())),
            "muhurat" => self.muhurat.open(&self.voice, from, purpose.parse().unwrap_or(0)),
            _ => {}
        }
    }

    /// Every few seconds: moves on what depends on the clock.
    pub fn tick(&mut self) {
        if self.is_today && self.shown != self.voice.today() {
            self.today();
        } else {
            self.show_now();
        }
        if self.page == "degrees" {
            self.degrees.tick();
        }
    }

    // Filling the pages.

    fn show(&mut self, date: Date) {
        self.shown = in_range(date);
        let date = self.shown;
        let voice = self.voice.clone();
        let day = Day::new(date, &voice.site);
        let first = day.tithi[0].index;

        self.is_today = date == voice.today();
        self.day_number = voice.digits(date.day());
        self.month_year = voice.month_year(date);
        self.weekday = voice.weekday(date).into();
        self.lunar = voice.half_month(day.month, first);
        self.tithi = voice.tithi(first).into();
        // In Gujarat the year begins after Diwali, not in Chaitra.
        let late = voice.lang.code == "gu" && day.month.amanta < 7;
        let era = |i, year: i32| format!("{} {}", voice.name("eras", i), voice.digits(year));
        self.era = format!("{}  ·  {}", era(0, day.vikram - i32::from(late)), era(1, day.vikram - 135));
        self.phase = first;

        let none = "—".to_string();
        let sun = |t: f64| if day.sun.real { voice.clock(t) } else { none.clone() };
        let moon = |t: Option<f64>| t.map_or(none.clone(), |t| voice.clock_on(t, date));
        (self.sunrise, self.sunset) = (sun(day.sun.rise), sun(day.sun.set));
        (self.moonrise, self.moonset) = (moon(day.moonrise), moon(day.moonset));
        self.signs = format!(
            "{} {}  ·  {} {}",
            voice.name("moon_sign", 0),
            voice.moon_signs(&day),
            voice.name("sun_sign", 0),
            voice.sign(day.sun_sign)
        );
        self.bhadra = bhadra(day.sun.rise, day.next_rise);
        self.day = Some(day);
        self.shadow = eclipse_of(date, &voice);
        let yesterday = date.saturating_sub(jiff::Span::new().days(1));
        let last = date.saturating_add(jiff::Span::new().days(AHEAD));
        let all = kept(yesterday, last, &voice.site);
        self.held = held(&all, date, &voice);
        self.show_now();

        let coming = |(on, what): (Date, Kept)| Coming {
            name: voice.kept(what),
            date: voice.day_month(on),
            left: voice.days_to(on, date),
            major: what.is_major(),
            on,
        };
        self.coming = all.into_iter().filter(|(on, _)| *on >= date).take(Self::COMING_MAX).map(coming).collect();
        self.refresh();
    }

    /// Everything that changes with the clock.
    fn show_now(&mut self) {
        let Some(day) = self.day.clone() else {
            return;
        };
        let voice = self.voice.clone();
        let now = voice.now();
        let live = self.is_today;
        let limbs = limb_rows(&day, &voice, live);
        let timing = |(i, slot): (usize, Option<Slot>)| Timing {
            name: voice.name("timings", i).into(),
            time: slot.map_or(voice.word("not_wednesday"), |s| voice.slot(s)),
            good: i < 2,
            now: live && slot.is_some_and(|s| s.holds(now)),
        };
        let times = [Some(day.brahma), day.abhijit, Some(day.rahu), Some(day.yamaganda), Some(day.gulika)];
        let mut timings: Vec<Timing> = times.into_iter().enumerate().map(timing).collect();
        timings.extend(self.bhadra.map(|b| Timing {
            name: voice.name("karanas", 6).into(),
            time: voice.slot_on(b, day.date),
            good: false,
            now: live && b.holds(now),
        }));
        self.pujas = self.held.iter().take(Self::PUJAS_MAX).map(|p| puja_row(p, day.date, &voice, live)).collect();
        self.eclipse = self.shadow.map(|e| voice.eclipse(&e)).unwrap_or_default();
        self.eclipse_times = self.shadow.and_then(|e| e.seen).map_or(Vec::new(), |s| {
            let end = s.slot.end;
            let row = |i: usize, start: f64, time: String| Timing {
                name: voice.name("grahan_times", i).into(),
                time,
                good: false,
                now: live && Slot { start, end }.holds(now),
            };
            let lasts = |i, start| row(i, start, voice.slot_on(Slot { start, end }, day.date));
            let peak = s.peak.map(|t| Timing { now: false, ..row(1, t, voice.clock_on(t, day.date)) });
            [Some(lasts(0, s.slot.start)), peak, Some(lasts(2, s.sutak)), Some(lasts(3, s.short_sutak))]
                .into_iter()
                .flatten()
                .collect()
        });
        let pieces = |all: &[(Choghadiya, Slot)]| {
            let piece = |(c, slot): &(Choghadiya, Slot)| Piece {
                name: voice.name("choghadiyas", *c as usize).into(),
                start: voice.clock(slot.start),
                worth: c.worth(),
                now: live && slot.holds(now),
            };
            all.iter().map(piece).collect::<Vec<_>>()
        };
        let (day_parts, night_parts) = (pieces(&day.day_parts), pieces(&day.night_parts));
        self.limbs = limbs;
        self.timings = timings;
        self.day_parts = day_parts;
        self.night_parts = night_parts;
        if live {
            self.show_moment(now, &voice, &day);
        }
    }

    fn show_moment(&mut self, now: f64, voice: &Voice, today: &Day) {
        // Before sunrise the night still belongs to yesterday.
        let holds = |d: &Day| d.sun.rise <= now && now < d.next_rise;
        if !self.current.as_ref().is_some_and(holds) {
            self.current = Some(if now < today.sun.rise {
                Day::new(today.date.saturating_sub(jiff::Span::new().days(1)), &voice.site)
            } else {
                today.clone()
            });
        }
        let Some(day) = &self.current else {
            return;
        };
        let mut parts = day.day_parts.iter().chain(&day.night_parts);
        let Some((what, slot)) = parts.find(|(_, s)| s.holds(now)) else {
            return;
        };
        let rahu = voice.name("timings", 2);
        let shadow = self.shadow.and_then(|e| Some((e, e.seen?, e.kept()?))).filter(|(_, _, kept)| kept.holds(now));
        let (name, worth, end) = if let Some((e, seen, _)) = shadow {
            let begun = seen.slot.holds(now);
            let name = if begun { voice.name("grahan", usize::from(e.moon)) } else { voice.name("grahan_times", 2) };
            (name, -1, if begun { seen.slot.end } else { seen.slot.start })
        } else if day.rahu.holds(now) {
            (rahu, -1, day.rahu.end)
        } else {
            (voice.name("choghadiyas", *what as usize), what.worth(), slot.end)
        };
        let is = voice.colon();
        let name = format!("{name}{is} {}", voice.name("worth", (worth + 1) as usize));
        let tithi = Limb::Tithi.span(now);
        let tithi_left = voice.left(tithi.end - now);
        let mut note = format!("{}  ·  {}{is} {tithi_left}", voice.left(end - now), voice.tithi(tithi.index));
        if now < day.rahu.start {
            let wait = voice.length(day.rahu.start - now);
            note += &format!("  ·  {rahu} {}", voice.lang.fill("within", &[&wait]));
        }
        self.now_time = voice.clock(now - 30.0);
        self.now_name = name;
        self.now_worth = worth;
        self.now_note = note;
    }

    fn show_month(&mut self, date: Date) {
        let voice = self.voice.clone();
        let site = &voice.site;
        self.grid = in_range(date).first_of_month();
        let (first, last) = (self.grid, self.grid.last_of_month());
        let marks = kept(first, last, site);
        let today = voice.today();
        let blank = first.weekday().to_sunday_zero_offset() as usize;
        let after = |on: Date| site.sun(on.saturating_add(jiff::Span::new().days(1))).rise;
        let tithis = Limb::Tithi.between(site.sun(first).rise, after(last));
        let mut cells: Vec<Cell> = vec![Cell::default(); blank];
        for n in 1..=last.day() {
            let Ok(on) = Date::new(first.year(), first.month(), n) else {
                continue;
            };
            let (rise, next_rise) = (site.sun(on).rise, after(on));
            let Some(span) = tithis.iter().find(|t| t.holds(rise)) else {
                continue;
            };
            let tithi = span.index;
            let skipped = tithis.iter().find(|t| t.start > rise && t.end <= next_rise);
            // Not what the tithi already says.
            let told = |k: Kept| match k {
                Kept::Purnima => tithi == 14,
                Kept::Amavasya => tithi == 29,
                _ => false,
            };
            let marks: Vec<Kept> = marks.iter().filter(|(d, k)| *d == on && !told(*k)).map(|(_, k)| *k).collect();
            // An eclipse goes before the festival of its day.
            let eclipse = marks.iter().find(|k| matches!(k, Kept::Eclipse(_)));
            let mark = eclipse.or(marks.first()).copied();
            cells.push(Cell {
                day: voice.digits(n),
                tithi: voice.tithi(tithi).into(),
                until: voice.until(span.end, on),
                skipped: skipped
                    .map(|t| format!("{} {}", voice.tithi(t.index), voice.until(t.end, on)))
                    .unwrap_or_default(),
                special: matches!(tithi, 10 | 14 | 25 | 29),
                phase: tithi,
                weekday: voice.short_weekday(on).into(),
                note: mark.map(|k| voice.kept(k)).unwrap_or_default(),
                major: mark.is_some_and(Kept::is_major),
                today: on == today,
                open: on == self.shown,
                sunday: cells.len() % 7 == 0,
                number: n,
            });
        }
        cells.resize(cells.len().next_multiple_of(7), Cell::default());
        self.weeks = cells.chunks(7).map(|days| Week { days: days.to_vec() }).collect();
        self.grid_title = voice.month_year(first);
        let (a, b) = (Day::new(first, site), Day::new(last, site));
        let (a, b) = (voice.month_of(&a), voice.month_of(&b));
        self.grid_lunar = if a == b { a } else { format!("{a} – {b}") };
    }
}

/// What is done on `date`: the pujas of the day, how its fast is broken on
/// the next one, and how that of the day before is broken now. With whether
/// it is only a moment.
fn held(all: &[(Date, Kept)], date: Date, voice: &Voice) -> Vec<(String, Slot, bool)> {
    let now = |on: Date, k: Kept| on == date || matches!(k, Kept::Ekadashi(_)) && on < date;
    let found = all.iter().filter(|(on, k)| now(*on, *k)).flat_map(|(on, k)| pujas(*on, *k, &voice.site));
    let mut rows: Vec<crate::puja::Puja> = Vec::new();
    for p in found {
        // Karwa Chauth is a Sankashti too, with the same moonrise.
        if !rows.iter().any(|r| r.act == p.act && r.start == p.start) {
            rows.push(p);
        }
    }
    rows.sort_by(|a, b| a.start.total_cmp(&b.start));
    rows.iter().map(|p| (voice.puja(p), Slot { start: p.start, end: p.end.unwrap_or(p.start) }, p.end.is_none())).collect()
}

/// Tithi, nakshatra, yoga and karana, with all that each goes through.
fn limb_rows(day: &Day, voice: &Voice, live: bool) -> Vec<LimbRow> {
    let now = voice.now();
    let row = |limb: usize, spans: &[Span], name: &dyn Fn(u32) -> &'static str| LimbRow {
        label: voice.name("limbs", limb).into(),
        parts: spans
            .iter()
            .take(4)
            .map(|s| Part {
                name: name(s.index).into(),
                until: if s.end < day.next_rise { voice.until(s.end, day.date) } else { voice.word("past_sunrise") },
                now: live && s.holds(now),
                over: live && s.end <= now,
            })
            .collect(),
    };
    vec![
        row(0, &day.tithi, &|n| voice.tithi(n)),
        row(1, &day.nakshatra, &|n| voice.name("nakshatras", n as usize)),
        row(2, &day.yoga, &|n| voice.name("yogas", n as usize)),
        row(3, &day.karana, &|n| voice.name("karanas", names::karana(n))),
    ]
}

fn puja_row((name, slot, moment): &(String, Slot, bool), date: Date, voice: &Voice, live: bool) -> PujaRow {
    PujaRow {
        name: name.clone(),
        time: if *moment { voice.clock_on(slot.start, date) } else { voice.slot_of(*slot, date) },
        now: live && slot.holds(voice.now()),
    }
}

/// The eclipse whose sutak or sight touches this day, or one of this day that
/// can't be seen.
fn eclipse_of(date: Date, voice: &Voice) -> Option<Eclipse> {
    let site = &voice.site;
    let (begin, end) = (site.midnight(date), site.midnight(date.saturating_add(jiff::Span::new().days(1))));
    let touches = |e: &Eclipse| match e.kept() {
        Some(kept) => kept.start < end && begin < kept.end,
        None => e.date(site) == date,
    };
    eclipses(begin - DAY, end + 2.0 * DAY, site).into_iter().find(touches)
}

pub fn in_range(date: Date) -> Date {
    let first = Date::new(MIN_YEAR, 1, 1).unwrap_or_default();
    let last = Date::new(MAX_YEAR, 12, 31).unwrap_or_default();
    date.clamp(first, last)
}

/// Degrees as people write them: `27.7`, `27.7° N`, `74 W`.
fn degrees(text: &str) -> Option<f64> {
    let text = plain(text).trim().to_uppercase();
    let number = text.trim_end_matches(|c: char| "NSEW°".contains(c) || c.is_whitespace());
    let value: f64 = number.parse().ok()?;
    let back = text.ends_with(['S', 'W']);
    Some(if back { -value.abs() } else { value })
}
