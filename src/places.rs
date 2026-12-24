//! The towns and villages of the world, from GeoNames (geonames.org, CC BY
//! 4.0). `tools/places.py` makes the files.

use std::sync::Arc;

/// Every village of the countries where many keep a panchang. The other
/// file has the towns of the whole world.
const VILLAGES: &[(&str, &[u8])] = &[
    ("India", include_bytes!("../data/villages/IN.z")),
    ("Nepal", include_bytes!("../data/villages/NP.z")),
    ("Bangladesh", include_bytes!("../data/villages/BD.z")),
    ("Sri Lanka", include_bytes!("../data/villages/LK.z")),
    ("Pakistan", include_bytes!("../data/villages/PK.z")),
    ("Bhutan", include_bytes!("../data/villages/BT.z")),
    ("Mauritius", include_bytes!("../data/villages/MU.z")),
    ("Fiji", include_bytes!("../data/villages/FJ.z")),
    ("Guyana", include_bytes!("../data/villages/GY.z")),
    ("Trinidad and Tobago", include_bytes!("../data/villages/TT.z")),
    ("Suriname", include_bytes!("../data/villages/SR.z")),
];

/// With fewer matches than this, the name may be mistyped.
const FEW: usize = 5;

/// All places, with one country in front. Unpacked only while someone looks
/// for a place.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Atlas {
    pub country: String,
    towns: Arc<Places>,
    villages: Option<Arc<Places>>,
}

impl Atlas {
    /// Opens at the country of this point.
    pub fn open(lat: f64, lon: f64) -> Option<Atlas> {
        let towns = Arc::new(Places::load()?);
        let country = towns.nearest(lat, lon)?.country().to_string();
        let villages = None;
        Some(Atlas { country: String::new(), towns, villages }.at(&country))
    }

    pub fn at(self, country: &str) -> Atlas {
        if self.country == country {
            return self;
        }
        let file = VILLAGES.iter().find(|v| v.0 == country);
        Atlas {
            country: country.into(),
            villages: file.and_then(|v| Places::unpack(v.1)).map(Arc::new),
            ..self
        }
    }

    /// The countries with this in their name, those that begin with it first.
    pub fn countries(&self, query: &str) -> Vec<String> {
        let query = query.trim().to_lowercase();
        let mut all: Vec<&str> = self.towns.areas.iter().map(|a| country_of(a)).collect();
        all.sort_unstable();
        all.dedup();
        all.retain(|c| c.to_lowercase().contains(&query));
        all.sort_by_key(|c| !c.to_lowercase().starts_with(&query));
        all.into_iter().map(String::from).collect()
    }

    /// Matches in the country, then in the rest of the world; but a place
    /// called just that, wherever it is, before those that only begin so. If
    /// there are few, also names that are nearly the same. All of the
    /// country for "".
    pub fn find(&self, query: &str, max: usize) -> Vec<Place> {
        let here = |c: &str| c == self.country;
        let mut found = self.towns.find(query, &here, max);
        if let Some(villages) = &self.villages {
            found.extend(villages.find(query, &here, max));
        }
        if !query.trim().is_empty() {
            found.extend(self.towns.find(query, &|c| !here(c), max));
        }
        // The sort keeps towns before villages that match as well.
        found.sort_by_key(|(rank, p)| match (rank, here(p.country())) {
            (0, true) => 0,
            (0, false) => 1,
            (rank, true) => 1 + rank,
            (rank, false) => 5 + rank,
        });
        if found.len() < FEW && found.first().is_none_or(|f| f.0 > 0) {
            let mut nearly = self.towns.nearly(query, max);
            nearly.sort_by_key(|(far, p)| (*far, !here(p.country())));
            nearly.retain(|(_, p)| found.iter().all(|f| f.1 != *p));
            found.extend(nearly);
        }
        found.into_iter().take(max).map(|f| f.1).collect()
    }

    pub fn nearest(&self, lat: f64, lon: f64) -> Option<Place> {
        self.towns.nearest(lat, lon)
    }
}

fn country_of(area: &str) -> &str {
    area.rsplit(", ").next().unwrap_or_default()
}

/// One file of places, the most populous first.
#[derive(PartialEq, Eq, Debug)]
pub struct Places {
    /// A line for each place: its name, then other ways to write it.
    text: String,
    /// The same in small letters.
    lower: String,
    starts: Vec<u32>,
    zones: Vec<String>,
    areas: Vec<String>,
    points: Vec<Point>,
}

/// Latitude and longitude in 1/10,000 degrees, and places in the lists.
#[derive(PartialEq, Eq, Debug)]
struct Point {
    lat: i32,
    lon: i32,
    area: u16,
    zone: u16,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Place {
    pub name: String,
    /// The state and country, and in some countries the district.
    pub area: String,
    pub lat: f64,
    pub lon: f64,
    pub zone: String,
}

impl Place {
    pub fn country(&self) -> &str {
        country_of(&self.area)
    }
}

/// How well a place matches, 0 is best.
type Found = Vec<(usize, Place)>;

impl Places {
    /// The towns of the world.
    pub fn load() -> Option<Places> {
        Places::unpack(include_bytes!("../data/places.z"))
    }

    /// `None` only if a file in the program is broken, which a test rules out.
    fn unpack(file: &[u8]) -> Option<Places> {
        let bytes = miniz_oxide::inflate::decompress_to_vec_zlib(file).ok()?;
        let number = |at: usize| Some(i32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        let (length, count) = (number(0)? as usize, number(4)? as usize);
        let mut lists = std::str::from_utf8(bytes.get(8..8 + length)?).ok()?.splitn(3, '\n');
        let mut list = || Some(lists.next()?.split('\t').map(String::from).collect::<Vec<_>>());
        let (zones, areas) = (list()?, list()?);
        let text = lists.next()?.to_string();

        // Four columns: latitudes, longitudes, areas, time zones.
        let columns = bytes.get(8 + length..8 + length + count * 12)?;
        let (lats, rest) = columns.split_at(count * 4);
        let (lons, rest) = rest.split_at(count * 4);
        let (area, zone) = rest.split_at(count * 2);
        let long = |c: &[u8], i: usize| i32::from_le_bytes([c[i * 4], c[i * 4 + 1], c[i * 4 + 2], c[i * 4 + 3]]);
        let short = |c: &[u8], i: usize| u16::from_le_bytes([c[i * 2], c[i * 2 + 1]]);
        let point = |i| Point {
            lat: long(lats, i),
            lon: long(lons, i),
            area: short(area, i),
            zone: short(zone, i),
        };
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(at, _)| at as u32 + 1));
        Some(Places {
            lower: text.to_lowercase(),
            text,
            starts,
            zones,
            areas,
            points: (0..count).map(point).collect(),
        })
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn get(&self, index: usize) -> Place {
        let p = &self.points[index];
        let line = self.text[self.starts[index] as usize..].lines().next().unwrap_or_default();
        Place {
            name: line.split('\t').next().unwrap_or_default().into(),
            area: self.areas[p.area as usize].clone(),
            lat: f64::from(p.lat) / 1e4,
            lon: f64::from(p.lon) / 1e4,
            zone: self.zones[p.zone as usize].clone(),
        }
    }

    /// The best matches, big places first: "pune", "springfield, ill",
    /// "springfield illinois", "काशी".
    fn find(&self, query: &str, country: &dyn Fn(&str) -> bool, max: usize) -> Found {
        let query = query.trim().to_lowercase();
        if let Some((name, area)) = query.split_once(',') {
            return self.matching(name.trim(), area.trim(), country, max);
        }
        let mut found = self.matching(&query, "", country, max);
        for (at, _) in query.rmatch_indices(' ') {
            if !found.is_empty() {
                break;
            }
            found = self.matching(query[..at].trim(), query[at..].trim(), country, max);
        }
        found
    }

    fn matching(&self, name: &str, area: &str, country: &dyn Fn(&str) -> bool, max: usize) -> Found {
        // For each area: may it be there, and is it called just that itself?
        let look = |a: &String| {
            let small = a.to_lowercase();
            let whole = !name.is_empty() && small.split(", ").any(|part| part == name);
            (country(country_of(a)) && small.contains(area), whole)
        };
        let areas: Vec<(bool, bool)> = self.areas.iter().map(look).collect();
        // Called just that, in a district, state or country called that,
        // begins so, and has a word that begins so.
        let mut ranks: [Vec<usize>; 4] = Default::default();
        for (i, (line, p)) in self.lower.lines().zip(&self.points).enumerate() {
            let (there, whole) = areas[p.area as usize];
            if !there {
                continue;
            }
            let rank = if line.contains(name) {
                let best = |known: &str| match known.strip_prefix(name) {
                    Some("") => 0,
                    Some(_) => 2,
                    None if known.match_indices(name).any(|(at, _)| known[..at].ends_with([' ', '-', '('])) => 3,
                    None => 4,
                };
                line.split('\t').map(best).min().unwrap_or(4)
            } else {
                4
            };
            let rank = if whole { rank.min(1) } else { rank };
            if let Some(list) = ranks.get_mut(rank)
                && list.len() < max
            {
                list.push(i);
            }
        }
        let ranked = ranks.into_iter().enumerate().flat_map(|(rank, list)| list.into_iter().map(move |i| (rank, i)));
        ranked.take(max).map(|(rank, i)| (rank, self.get(i))).collect()
    }

    /// For "kathamandu" or "banglore": names a letter or two away, and how far.
    fn nearly(&self, query: &str, max: usize) -> Found {
        let query: Vec<char> = query.trim().to_lowercase().chars().collect();
        let most = match query.len() {
            0..=3 => return Vec::new(),
            4..=6 => 1,
            _ => 2,
        };
        let far = |line: &str| line.split('\t').filter_map(|known| typos(&query, known, most)).min();
        let mut found: Vec<(usize, usize)> =
            self.lower.lines().enumerate().filter_map(|(i, line)| Some((far(line)?, i))).collect();
        found.sort_unstable();
        found.into_iter().take(max).map(|(far, i)| (far, self.get(i))).collect()
    }

    /// The place closest to a point.
    pub fn nearest(&self, lat: f64, lon: f64) -> Option<Place> {
        let narrow = lat.to_radians().cos();
        let far = |p: &Point| {
            let east = (f64::from(p.lon) / 1e4 - lon + 540.0).rem_euclid(360.0) - 180.0;
            (f64::from(p.lat) / 1e4 - lat).powi(2) + (east * narrow).powi(2)
        };
        let (index, _) = self.points.iter().enumerate().min_by(|a, b| far(a.1).total_cmp(&far(b.1)))?;
        Some(self.get(index))
    }

    /// The biggest places of a time zone.
    pub fn biggest_in(&self, zone: &str, max: usize) -> Vec<Place> {
        let Some(zone) = self.zones.iter().position(|z| z == zone) else {
            return Vec::new();
        };
        let there = (0..self.len()).filter(|i| usize::from(self.points[*i].zone) == zone);
        there.take(max).map(|i| self.get(i)).collect()
    }
}

/// How many letters were added, left out, changed or swapped with the next
/// one, if no more than `most`.
fn typos(query: &[char], known: &str, most: usize) -> Option<usize> {
    // Letters take up to 4 bytes, so this rules out only what is too short.
    if known.len() + most < query.len() || known.chars().next() != query.first().copied() {
        return None;
    }
    let known: Vec<char> = known.chars().collect();
    if known.len().abs_diff(query.len()) > most {
        return None;
    }
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=known.len()).collect();
    for (i, q) in query.iter().enumerate() {
        let mut row = vec![i + 1];
        for (j, k) in known.iter().enumerate() {
            let mut n = (last[j] + usize::from(q != k)).min(last[j + 1] + 1).min(row[j] + 1);
            if i > 0 && j > 0 && *q == known[j - 1] && query[i - 1] == *k {
                n = n.min(before[j - 1] + 1);
            }
            row.push(n);
        }
        if row.iter().all(|n| *n > most) {
            return None;
        }
        before = std::mem::replace(&mut last, row);
    }
    last.last().copied().filter(|n| *n <= most)
}
