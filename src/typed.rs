//! Dates and times as people type them.

use jiff::civil::{Date, Time};

/// Whether the ephemeris has this day.
fn known(date: Date) -> bool {
    (1851..=2148).contains(&date.year())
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
