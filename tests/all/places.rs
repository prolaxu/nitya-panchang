//! The places of the world, and finding them.

use nitya_panchang::places::{Atlas, Places};
use std::sync::LazyLock;

/// Unpacked once for all tests.
pub fn world() -> &'static Places {
    static WORLD: LazyLock<Places> = LazyLock::new(|| Places::load().unwrap());
    &WORLD
}

/// The search as someone in India meets it.
fn atlas() -> &'static Atlas {
    static ATLAS: LazyLock<Atlas> = LazyLock::new(|| Atlas::open(28.61, 77.21).unwrap());
    &ATLAS
}

#[test]
fn finds_places_as_people_write_them() {
    for (query, name, area) in [
        ("new delhi", "New Delhi", "India"),
        ("Pune", "Pune", "Maharashtra, India"),
        ("puri", "Puri", "Odisha, India"),
        ("ujjain", "Ujjain", "Madhya Pradesh, India"),
        // Old names, scripts of India, and letters without their marks.
        ("Benares", "Varanasi", "Uttar Pradesh, India"),
        ("bombay", "Mumbai", "Maharashtra, India"),
        ("वाराणसी", "Varanasi", "Uttar Pradesh, India"),
        ("சென்னை", "Chennai", "Tamil Nadu, India"),
        ("sao paulo", "São Paulo", "Brazil"),
        // One of many.
        ("springfield, ill", "Springfield", "Illinois, United States"),
        ("springfield illinois", "Springfield", "Illinois, United States"),
        ("london, canada", "London", "Ontario, Canada"),
        ("london", "London", "England, United Kingdom"),
        ("port louis", "Port Louis", "Mauritius"),
        ("suva", "Suva", "Fiji"),
        // As they are mistyped.
        ("kathamandu", "Kathmandu", "Nepal"),
        ("banglore", "Bengaluru", "Karnataka, India"),
        ("kolkatta", "Kolkata", "West Bengal, India"),
        ("varansai", "Varanasi", "Uttar Pradesh, India"),
    ] {
        let found = atlas().find(query, 8);
        // A mistyped name can be a village's real one, which comes first.
        let seen = if ["banglore", "kolkatta", "kathamandu", "varansai"].contains(&query) { 3 } else { 1 };
        let hit = found.iter().take(seen).any(|p| p.name == name && p.area.ends_with(area));
        assert!(hit, "{query}: {found:#?}");
    }
    assert!(atlas().find("goa", 8).iter().any(|p| p.area.ends_with("Goa, India")));
    assert!(atlas().find("qqqq", 8).is_empty() && atlas().find(",", 8).len() == 8);
    assert_eq!(atlas().find("", 8).len(), 8, "the biggest cities");
}

#[test]
fn every_place_is_whole() {
    assert!(world().len() > 220_000);
    let mut zones = std::collections::HashSet::new();
    for p in (0..world().len()).map(|i| world().get(i)) {
        assert!(!p.name.is_empty() && !p.area.is_empty(), "{p:?}");
        assert!(nitya_panchang::settings::valid(p.lat, p.lon), "{p:?}");
        zones.insert(p.zone);
    }
    let missing: Vec<_> = zones.iter().filter(|z| jiff::tz::TimeZone::get(z).is_err()).collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn knows_the_nearest_and_the_biggest() {
    assert_eq!(world().nearest(-33.87, 151.21).unwrap().zone, "Australia/Sydney");
    // Over the 180th meridian: Fiji's Taveuni, not somewhere far west.
    assert!(world().nearest(-16.8, -179.99).unwrap().area.contains("Fiji"));
    assert_eq!(world().biggest_in("America/New_York", 1)[0].name, "New York City");
    assert!(world().biggest_in("Nowhere/No", 8).is_empty());
}

#[test]
fn a_country_has_its_own_places() {
    assert_eq!(atlas().country, "India");
    let nepal = atlas().clone().at("Nepal");
    assert_eq!(nepal.find("", 3).iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Kathmandu", "Pokhara", "Bharatpur"]);
    assert!(nepal.find("", 500).iter().all(|p| p.country() == "Nepal"));
    for (query, name) in [("ktm", "Kathmandu"), ("birgunj", "Birganj"), ("nagarjun", "Nagarjun"), ("itahari", "Itahari")] {
        let found = nepal.find(query, 5);
        assert!(found[0].name == name && found[0].country() == "Nepal", "{query}: {found:?}");
    }
    // By district, and still the rest of the world after it.
    assert!(nepal.find("chitwan", 50).iter().filter(|p| p.area.starts_with("Chitwan, ")).count() > 20);
    assert_eq!(nepal.find("london", 5)[0].country(), "United Kingdom");
    assert_eq!(nepal.countries("ind")[0], "India");
    assert!(nepal.countries("").len() > 200);
}

#[test]
fn every_village_file_opens() {
    for country in ["India", "Nepal", "Bangladesh", "Sri Lanka", "Pakistan", "Bhutan", "Mauritius", "Fiji", "Guyana", "Trinidad and Tobago", "Suriname"] {
        let there = atlas().clone().at(country).find("", 100_000);
        let towns = (0..world().len()).filter(|i| world().get(*i).country() == country).take(100_000).count();
        assert!(there.len() > towns, "{country}: {} and {towns}", there.len());
        assert!(there.iter().all(|p| p.country() == country && jiff::tz::TimeZone::get(&p.zone).is_ok()), "{country}");
    }
}
