//! The sky: angles of the Sun and Moon from `astroeph`, and when they cross
//! the boundaries that a panchang is made of. Times are Unix seconds.

use astroeph::eclipses::{EclipsePhase, ShadowEnlargement, SolarEclipseKind};
use astroeph::{Ayanamsha, Body, Engine, EventKind, Refraction, RiseSetOptions, Time, Zodiac};
use std::sync::OnceLock;

pub const DAY: f64 = 86_400.0;
const SIDEREAL: Zodiac = Zodiac::Sidereal(Ayanamsha::Lahiri);

fn engine() -> &'static Engine {
    static ENGINE: OnceLock<Engine> = OnceLock::new();
    ENGINE.get_or_init(|| Engine::load_built_in().expect("the built-in ephemeris is valid"))
}

fn time(unix: f64) -> Time {
    let days = (unix / DAY).floor();
    let secs = unix - days * DAY;
    let date = jiff::civil::date(1970, 1, 1)
        .checked_add(jiff::Span::new().days(days as i64))
        .expect("dates are kept within MIN_YEAR and MAX_YEAR");
    let (h, m) = ((secs / 3600.0) as u32, (secs % 3600.0 / 60.0) as u32);
    let s = secs - f64::from(h * 3600 + m * 60);
    let (y, mo, d) = (date.year().into(), date.month() as u32, date.day() as u32);
    Time::from_local(y, mo, d, h, m, s.min(59.999_999), 0.0).expect("a valid date and time")
}

fn unix(t: Time) -> f64 {
    let d = t.to_local(0.0).expect("a time near a valid one");
    let date = jiff::civil::date(d.year as i16, d.month as i8, d.day as i8);
    let days = (date - jiff::civil::date(1970, 1, 1)).get_days();
    f64::from(days) * DAY + f64::from(d.hour * 3600 + d.minute * 60) + d.second
}

/// The angles that divide time. Each grows steadily and is cut in equal parts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Limb {
    Tithi,
    Karana,
    Nakshatra,
    Yoga,
    MoonSign,
    SunSign,
}

impl Limb {
    /// Degrees in one part, and how many parts make the circle.
    fn parts(self) -> (f64, u32) {
        match self {
            Limb::Tithi => (12.0, 30),
            Limb::Karana => (6.0, 60),
            Limb::Nakshatra | Limb::Yoga => (360.0 / 27.0, 27),
            Limb::MoonSign | Limb::SunSign => (30.0, 12),
        }
    }

    /// Mean speed, degrees a day.
    fn speed(self) -> f64 {
        match self {
            Limb::Tithi | Limb::Karana => 12.190_75,
            Limb::Nakshatra | Limb::MoonSign => 13.176_4,
            Limb::Yoga => 14.162,
            Limb::SunSign => 0.985_6,
        }
    }

    pub fn angle(self, t: f64) -> f64 {
        let zodiac = match self {
            Limb::Tithi | Limb::Karana => Zodiac::Tropical,
            _ => SIDEREAL,
        };
        let l = engine()
            .longitudes(&[Body::Sun, Body::Moon], time(t), zodiac)
            .expect("the date is within the ephemeris");
        let (sun, moon) = (l[0], l[1]);
        let angle = match self {
            Limb::Tithi | Limb::Karana => moon - sun,
            Limb::Nakshatra | Limb::MoonSign => moon,
            Limb::Yoga => moon + sun,
            Limb::SunSign => sun,
        };
        angle.rem_euclid(360.0)
    }

    /// Which part it is in, from 0.
    pub fn at(self, t: f64) -> u32 {
        let (width, count) = self.parts();
        ((self.angle(t) / width) as u32).min(count - 1)
    }

    /// When the angle is `target`, near `guess` (within half a turn). The
    /// speed is never far from its mean, so this settles in a few steps.
    pub fn when(self, target: f64, guess: f64) -> f64 {
        let mut t = guess;
        for _ in 0..30 {
            let off = (target - self.angle(t) + 180.0).rem_euclid(360.0) - 180.0;
            let step = off / self.speed() * DAY;
            t += step;
            if step.abs() < 0.02 {
                break;
            }
        }
        t
    }

    /// The part in force at `t`.
    pub fn span(self, t: f64) -> Span {
        let (width, _) = self.parts();
        let index = self.at(t);
        let angle = self.angle(t);
        let from = f64::from(index) * width;
        let per_degree = DAY / self.speed();
        Span {
            index,
            start: self.when(from, t - (angle - from) * per_degree),
            end: self.when(from + width, t + (from + width - angle) * per_degree),
        }
    }

    /// The part that follows `span`.
    pub fn after(self, span: Span) -> Span {
        let (width, count) = self.parts();
        let index = (span.index + 1) % count;
        let guess = span.end + width / self.speed() * DAY;
        Span {
            index,
            start: span.end,
            end: self.when(f64::from(index + 1) * width, guess),
        }
    }

    /// Every part in force at some moment between `from` and `to`.
    pub fn between(self, from: f64, to: f64) -> Vec<Span> {
        let mut spans = vec![self.span(from)];
        while spans[spans.len() - 1].end < to {
            spans.push(self.after(spans[spans.len() - 1]));
        }
        spans
    }
}

/// One tithi, nakshatra, ..., by its number from 0.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Span {
    pub index: u32,
    pub start: f64,
    pub end: f64,
}

impl Span {
    pub fn holds(&self, t: f64) -> bool {
        self.start <= t && t < self.end
    }
}

/// The centre of the body, without the air.
const BARE: RiseSetOptions = RiseSetOptions {
    refraction: Refraction::None,
    limb: astroeph::Limb::Center,
    horizon_altitude_deg: 0.0,
};

/// The first rising (or setting) of the Sun or Moon within 25 hours after
/// `after`. None in polar day and night, and on the day a month when the
/// Moon has no rising.
///
/// The Sun rises with its upper edge, lifted by the air, as in every almanac.
/// For the Moon panchangs count its centre and leave the air out, which is 4
/// or 5 minutes later; drikpanchang.com does the same.
pub fn rise_set(moon: bool, rise: bool, lat: f64, lon: f64, after: f64) -> Option<f64> {
    let place = astroeph::Place::new(lat, lon, 0.0).ok()?;
    let body = if moon { Body::Moon } else { Body::Sun };
    let kind = if rise { EventKind::Rise } else { EventKind::Set };
    let (from, end) = (time(after), time(after + 25.0 * 3600.0));
    let options = if moon {
        BARE
    } else {
        RiseSetOptions::default()
    };
    let event = if lat.abs() < 60.0 {
        engine().next_rise_set(body, &place, from, kind, &options).ok()?
    } else {
        // Near the poles the quick search can look 400 days ahead.
        let all = engine().rise_set(body, &place, from, end, &options).ok()?;
        all.into_iter().find(|e| e.kind == kind)
    };
    event.filter(|e| e.time < end).map(|e| unix(e.time))
}

/// The nine grahas but Ketu, in the order of the list `grahas` in `lang/`.
const GRAHAS: [Body; 8] = [
    Body::Sun,
    Body::Moon,
    Body::Mars,
    Body::Mercury,
    Body::Jupiter,
    Body::Venus,
    Body::Saturn,
    Body::MeanNode,
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Graha {
    /// Sidereal, 0 to 360.
    pub longitude: f64,
    pub retrograde: bool,
}

/// Where the grahas are at `t`: Sun, Moon, Mars, Mercury, Jupiter, Venus,
/// Saturn, Rahu (the mean node) and Ketu, across from it.
pub fn grahas(t: f64) -> Vec<Graha> {
    let all = engine().positions(&GRAHAS, time(t), SIDEREAL).expect("the date is within the ephemeris");
    let mut found: Vec<Graha> =
        all.iter().map(|p| Graha { longitude: p.longitude_deg, retrograde: p.retrograde }).collect();
    let rahu = found[7];
    let longitude = (rahu.longitude + 180.0).rem_euclid(360.0);
    found.push(Graha { longitude, ..rahu });
    found
}

/// The two whose absence from the sky stops weddings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Star {
    Jupiter,
    Venus,
}

/// Whether the Sun's light hides it on the day that begins at `midnight`: it
/// doesn't rise long enough before the Sun, nor did it set long enough after
/// it the evening before. "Long" is counted in degrees that the sky turns, by
/// the old rule: 11 for Jupiter and 8 for Venus. Venus on its way out in the
/// evening is seen a little earlier, as drikpanchang.com's dates show.
pub fn hidden(star: Star, lat: f64, lon: f64, midnight: f64) -> bool {
    let body = if star == Star::Jupiter { Body::Jupiter } else { Body::Venus };
    let turn = |body: Body, rise: bool, after: f64| -> Option<f64> {
        let place = astroeph::Place::new(lat, lon, 0.0).ok()?;
        let kind = if rise { EventKind::Rise } else { EventKind::Set };
        let event = engine().next_rise_set(body, &place, time(after), kind, &BARE).ok()??;
        Some(unix(event.time))
    };
    let degrees = |seconds: f64| ((seconds / DAY + 0.5).rem_euclid(1.0) - 0.5) * 360.0;
    let evening = midnight - 12.0 * 3600.0;
    let arcs = || {
        let before = degrees(turn(Body::Sun, true, midnight)? - turn(body, true, midnight)?);
        let after = degrees(turn(body, false, evening)? - turn(Body::Sun, false, evening)?);
        Some((before, after))
    };
    let Some((before, after)) = arcs() else {
        return false;
    };
    let retrograde = || engine().position(body, time(midnight), SIDEREAL).is_ok_and(|p| p.retrograde);
    let (morning, evening) = match star {
        Star::Jupiter => (11.0, 11.0),
        Star::Venus if retrograde() => (8.0, 8.0),
        Star::Venus => (8.0, 6.7),
    };
    // Across the sky from the Sun both would be negative too.
    before.abs() < 60.0 && before < morning && after < evening
}

/// An eclipse: of the Sun as from one place, with its horizon left out, or of
/// the Moon, which is the same from everywhere.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shadow {
    pub moon: bool,
    /// When it is deepest on the whole Earth, and at the place.
    pub greatest: f64,
    pub peak: f64,
    /// First and last touch. None if an eclipse of the Sun misses the place.
    pub partial: Option<(f64, f64)>,
    /// While it is total, or a ring.
    pub deep: Option<(f64, f64)>,
    pub ring: bool,
}

/// The eclipses that are deepest between `from` and `to`; not those of the
/// Moon in the outer shadow only.
pub fn shadows(from: f64, to: f64, lat: f64, lon: f64) -> Vec<Shadow> {
    let Ok(place) = astroeph::Place::new(lat, lon, 0.0) else {
        return Vec::new();
    };
    let (start, end) = (time(from), time(to));
    let within = "the date is within the ephemeris";
    let both = |p: EclipsePhase| (unix(p.begin.time), unix(p.end.time));
    let of_moon = engine().lunar_eclipses(start, end, ShadowEnlargement::Danjon).expect(within);
    let mut found: Vec<Shadow> = of_moon
        .into_iter()
        .filter(|e| e.partial.is_some())
        .map(|e| Shadow {
            moon: true,
            greatest: unix(e.greatest.time),
            peak: unix(e.greatest.time),
            partial: e.partial.map(both),
            deep: e.total.map(both),
            ring: false,
        })
        .collect();
    let of_sun = engine().solar_eclipses(start, end).expect(within);
    if of_sun.is_empty() {
        return found;
    }
    let here = engine().solar_eclipses_at(&place, start, end).expect(within);
    for e in of_sun {
        let greatest = unix(e.greatest.time);
        let local = here.iter().find(|l| (unix(l.maximum.time) - greatest).abs() < DAY / 2.0);
        found.push(Shadow {
            moon: false,
            greatest,
            peak: local.map_or(greatest, |l| unix(l.maximum.time)),
            partial: local.map(|l| both(l.partial)),
            deep: local.and_then(|l| l.central).map(both),
            ring: local.is_some_and(|l| l.kind == SolarEclipseKind::Annular),
        });
    }
    found
}

/// The piece of these few hours in which the Sun or Moon is up, by the same
/// horizon as `rise_set`.
pub fn while_up(moon: bool, start: f64, end: f64, lat: f64, lon: f64) -> Option<(f64, f64)> {
    let place = astroeph::Place::new(lat, lon, 0.0).ok()?;
    let (body, edge) = if moon { (Body::Moon, 0.0) } else { (Body::Sun, -0.833) };
    let up = engine().altitude_azimuth(body, &place, time(start)).ok()?.altitude_deg > edge;
    let next = |rise: bool| rise_set(moon, rise, lat, lon, start).filter(|t| *t < end);
    if up { Some((start, next(false).unwrap_or(end))) } else { Some((next(true)?, end)) }
}

/// The sidereal lagna, the point of the zodiac that rises in the east at `t`.
/// None near the poles, where it doesn't go round steadily.
pub fn lagna(lat: f64, lon: f64, t: f64) -> Option<f64> {
    if lat.abs() > 60.0 {
        return None;
    }
    let place = astroeph::Place::new(lat, lon, 0.0).ok()?;
    let houses = engine().houses_at(&place, time(t), astroeph::HouseSystem::WholeSign, SIDEREAL).ok()?;
    Some(houses.angles.ascendant_deg)
}

/// When each of the twelve signs next begins to rise after `from`: the stars
/// take four minutes less than a day to go round, so each does within one.
pub fn lagna_starts(lat: f64, lon: f64, from: f64) -> Option<[f64; 12]> {
    const STEP: f64 = 900.0;
    let mut starts = [f64::NAN; 12];
    let (mut a, mut there) = (from, lagna(lat, lon, from)?);
    while starts.iter().any(|s| s.is_nan()) && a < from + DAY + STEP {
        let (b, then) = (a + STEP, lagna(lat, lon, a + STEP)?);
        let old = (there / 30.0) as usize % 12;
        let signs = ((then / 30.0) as usize + 12 - old) % 12;
        // More than one in a quarter of an hour, far in the north.
        for sign in (1..=signs).map(|n| (old + n) % 12).filter(|_| signs < 6) {
            let target = sign as f64 * 30.0;
            let (mut low, mut high) = (a, b);
            while high - low > 1.0 {
                let middle = (low + high) / 2.0;
                let past = (lagna(lat, lon, middle)? - target + 180.0).rem_euclid(360.0) - 180.0;
                if past < 0.0 { low = middle } else { high = middle }
            }
            if starts[sign].is_nan() {
                starts[sign] = high;
            }
        }
        (a, there) = (b, then);
    }
    starts.iter().all(|s| !s.is_nan()).then_some(starts)
}

/// When the sidereal lagna, the point of the zodiac that rises in the east,
/// next is at `target` degrees after `from`. None near the poles, where it
/// doesn't go round steadily.
pub fn lagna_reaches(target: f64, lat: f64, lon: f64, from: f64) -> Option<f64> {
    if lat.abs() > 60.0 {
        return None;
    }
    let place = astroeph::Place::new(lat, lon, 0.0).ok()?;
    // How far it still has to go, or how far it is past it, as a minus.
    let past = |t: f64| -> Option<f64> {
        let houses = engine().houses_at(&place, time(t), astroeph::HouseSystem::WholeSign, SIDEREAL).ok()?;
        Some((houses.angles.ascendant_deg - target + 180.0).rem_euclid(360.0) - 180.0)
    };
    const STEP: f64 = 900.0;
    let mut start = from;
    while start < from + DAY {
        let (a, b) = (past(start)?, past(start + STEP)?);
        if a < 0.0 && b >= 0.0 && b - a < 90.0 {
            let (mut low, mut high) = (start, start + STEP);
            while high - low > 1.0 {
                let middle = (low + high) / 2.0;
                if past(middle)? < 0.0 { low = middle } else { high = middle }
            }
            return Some(high);
        }
        start += STEP;
    }
    None
}
