//! What the user chose, kept in a small text file.

use crate::lang;
use crate::panchang::Site;
use crate::places::Places;
use jiff::tz::TimeZone;
use ruvi::theme::Mode;
use std::path::{Path, PathBuf};

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub place: String,
    pub lat: f64,
    pub lon: f64,
    pub zone: String,
    /// The code of the language, like `hi`.
    pub lang: &'static str,
    pub clock_24: bool,
    /// Months that end at the new moon, as in the south and west of India.
    pub amanta: bool,
    /// The digits of the language's own script, like १२३.
    pub own_digits: bool,
    /// A notice on the evening before a festival or fast.
    pub remind_fasts: bool,
    /// A notice a quarter of an hour before Rahu Kaal.
    pub remind_rahu: bool,
    /// Dark, light, or as the system is.
    pub look: Mode,
}

impl Default for Settings {
    /// New Delhi, in the computer's language.
    fn default() -> Self {
        let lang = lang::of_system();
        Settings {
            place: "New Delhi".into(),
            lat: 28.6358,
            lon: 77.2245,
            zone: "Asia/Kolkata".into(),
            lang,
            clock_24: false,
            amanta: lang::Lang::new(lang).amanta.unwrap_or(false),
            own_digits: lang::Lang::new(lang).own_digits(),
            remind_fasts: false,
            remind_rahu: false,
            look: Mode::Auto,
        }
    }
}

impl Settings {
    /// For the first start: the biggest city in the computer's time zone, or
    /// New Delhi, also for the rest of India.
    pub fn first() -> Settings {
        let mut s = Settings::default();
        let zone = TimeZone::system();
        let zone = zone.iana_name().filter(|z| *z != s.zone);
        if let Some(here) = zone.and_then(|z| Places::load()?.biggest_in(z, 1).pop()) {
            (s.place, s.lat, s.lon, s.zone) = (here.name, here.lat, here.lon, here.zone);
        }
        s
    }

    pub fn site(&self) -> Site {
        Site {
            lat: self.lat,
            lon: self.lon,
            tz: TimeZone::get(&self.zone).unwrap_or_else(|_| TimeZone::system()),
        }
    }

    /// Lines of `name = value`. What is missing or makes no sense stays as
    /// it is by default.
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let (mut lat, mut lon, mut own_digits) = (None, None, None);
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match name.trim() {
                "place" if !value.is_empty() => s.place = value.into(),
                "latitude" => lat = value.parse().ok(),
                "longitude" => lon = value.parse().ok(),
                "zone" if TimeZone::get(value).is_ok() => s.zone = value.into(),
                "language" => s.lang = lang::known(value).unwrap_or(s.lang),
                // As it was when there were only two.
                "hindi" => s.lang = if value == "true" { "hi" } else { "en" },
                "clock_24" => s.clock_24 = value == "true",
                "amanta" => s.amanta = value == "true",
                "own_digits" => own_digits = Some(value == "true"),
                "remind_fasts" => s.remind_fasts = value == "true",
                "remind_rahu" => s.remind_rahu = value == "true",
                "look" => s.look = value.parse().unwrap_or(s.look),
                _ => {}
            }
        }
        // A file from before there was a choice.
        s.own_digits = own_digits.unwrap_or(lang::Lang::new(s.lang).own_digits());
        match (lat, lon) {
            (Some(lat), Some(lon)) if valid(lat, lon) => (s.lat, s.lon) = (lat, lon),
            // A place without its coordinates would show another's times.
            _ => {
                let d = Settings::default();
                (s.place, s.lat, s.lon, s.zone) = (d.place, d.lat, d.lon, d.zone);
            }
        }
        s
    }

    pub fn text(&self) -> String {
        format!(
            "place = {}\nlatitude = {}\nlongitude = {}\nzone = {}\nlanguage = {}\nclock_24 = {}\namanta = {}\n\
             own_digits = {}\nremind_fasts = {}\nremind_rahu = {}\nlook = {}\n",
            self.place,
            self.lat,
            self.lon,
            self.zone,
            self.lang,
            self.clock_24,
            self.amanta,
            self.own_digits,
            self.remind_fasts,
            self.remind_rahu,
            self.look
        )
    }

    pub fn load(file: &Path) -> Settings {
        std::fs::read_to_string(file).map_or_else(|_| Settings::first(), |t| Settings::parse(&t))
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        write(file, &self.text())
    }
}

/// Writes a file of ours whole or not at all: a full disk must not cost the
/// user what was there.
pub fn write(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let new = file.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::rename(new, file)
}

pub fn valid(lat: f64, lon: f64) -> bool {
    lat.abs() <= 90.0 && lon.abs() <= 180.0
}

/// Where the settings are, by the custom of each system.
pub fn file() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let folder = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
    };
    folder.map(|f| f.join("nitya-panchang/settings.txt"))
}
