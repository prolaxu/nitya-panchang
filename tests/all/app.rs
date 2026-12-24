//! The window, driven as a user would. Nothing here reads or writes the
//! user's own settings.

use nitya_panchang::settings::Settings;
use nitya_panchang::{Clock, ui};
use ruvi::testing::Screen;

fn delhi() -> Settings {
    Settings {
        place: "New Delhi".into(),
        lat: 28.6139,
        lon: 77.209,
        zone: "Asia/Kolkata".into(),
        lang: "en",
        clock_24: false,
        amanta: false,
        own_digits: false,
        remind_fasts: false,
        remind_rahu: false,
    }
}

/// 2026-12-24 at this time in New Delhi.
fn at(hour: i64, minute: i64) -> f64 {
    (1_798_050_600 + hour * 3600 + minute * 60) as f64
}

fn open(settings: Settings, now: f64) -> Screen<ui::UiState, Clock> {
    let mut state = ui::UiState::new();
    state.almanac.hold(settings, now);
    Screen::with_app(state, Clock)
}

/// With `SHOTS=folder`, saves what is on screen there.
fn shot(s: &mut Screen<ui::UiState, Clock>, name: &str) {
    if let Some(folder) = std::env::var_os("SHOTS") {
        let file = std::path::Path::new(&folder).join(name);
        s.screenshot(&ui::WINDOW, file).unwrap();
    }
}

#[test]
fn shows_today_and_moves_between_days() {
    let mut s = open(delhi(), at(14, 0));
    s.resize(1040.0, 1080.0);
    for text in ["24", "Thursday", "Pausha Krishna", "7:11 AM", "Vikram Samvat 2083  ·  Shaka 1948"] {
        assert!(s.shows(text), "{text}");
    }
    assert!(s.shows("Rahu Kaal: avoid new beginnings"), "it is 1:38 to 2:55 PM");
    shot(&mut s, "day.png");
    s.check();
    s.press(ruvi::NamedKey::ArrowRight);
    assert!(s.shows("Friday") && !s.shows("2:00 PM"), "no clock on another day");
    s.click("Go to today");
    assert!(s.shows("Thursday"));
}

#[test]
fn before_sunrise_is_still_last_night() {
    // Wednesday's night, 17:30 to 7:11, has eight parts of 1 h 43 min:
    // Udveg, Shubh, Amrit, Char, Rog, Kaal, Labh, Udveg.
    let s = open(delhi(), at(6, 30));
    assert_eq!(s.ui().almanac.now_name, "Udveg: avoid new beginnings");
    let s = open(delhi(), at(3, 0));
    assert_eq!(s.ui().almanac.now_name, "Kaal: avoid new beginnings");
}

#[test]
fn the_month_opens_a_day() {
    let mut s = open(delhi(), at(10, 0));
    s.resize(1040.0, 860.0);
    s.click("Month");
    assert!(s.shows("December 2026") && s.shows("Margashirsha – Pausha"));
    assert!(s.shows("Mokshada Ekadashi"));
    // The full moon comes and goes between two sunrises, the 23rd's and 24th's.
    assert_eq!(s.ui().almanac.weeks[3].days[3].note, "Purnima");
    shot(&mut s, "month.png");
    s.check();
    s.click("Mokshada Ekadashi");
    assert!(s.shows("Sunday") && s.shows("Margashirsha Shukla"));
    s.ui_mut().almanac.open_month();
    for _ in 0..11 {
        s.ui_mut().almanac.step_month(-1);
    }
    s.update();
    assert!(s.shows("January 2026") && s.shows("Vasant Panchami"));
}

#[test]
fn choosing_a_place_changes_the_times() {
    let mut s = open(delhi(), at(10, 0));
    s.click("New Delhi");
    s.type_text("lond");
    shot(&mut s, "place.png");
    s.check();
    s.click("London");
    assert!(s.shows("London") && s.shows("8:05 AM"), "{:?}", s.texts());
    assert!(s.shows("4:30 AM"), "the clock there");
    s.click("London");
    s.type_text("-33.87, 151.21");
    s.press(ruvi::NamedKey::Enter);
    assert!(!s.ui().almanac.choosing && s.shows("-33.87, 151.21"));
    s.click("-33.87, 151.21");
    s.type_text("qqqqqq");
    assert!(s.ui().almanac.choices.is_empty());
    s.press(ruvi::NamedKey::Enter);
    assert!(s.ui().almanac.choosing, "nothing to choose");
}

#[test]
fn a_country_then_its_city_or_a_point() {
    let mut s = open(delhi(), at(10, 0));
    s.click("New Delhi");
    assert!(s.shows("India") && s.shows("Mumbai"), "{:?}", s.texts());
    s.click("India");
    s.type_text("nep");
    s.click("Nepal");
    assert!(s.shows("Kathmandu") && s.shows("Pokhara") && !s.shows("Mumbai"));
    shot(&mut s, "nepal.png");
    s.check();
    s.click("Kathmandu");
    assert_eq!(s.ui().almanac.place, "Kathmandu");
    assert!(s.shows("10:15 AM"), "the clock there");

    // The boxes start at the place that is chosen.
    s.click("Kathmandu");
    assert!(s.shows("Nepal") && s.shows("27.7017"), "{:?}", s.texts());
    s.ui_mut().almanac.latitude = "95".into();
    s.click("Use");
    assert!(s.shows("Latitude goes from -90 to 90, longitude from -180 to 180"));
    shot(&mut s, "point.png");
    s.check();
    s.ui_mut().almanac.latitude = "40.71° N".into();
    s.ui_mut().almanac.longitude = "74 W".into();
    s.click("Use");
    assert!(!s.ui().almanac.choosing && s.shows("40.71, -74") && s.shows("11:30 PM"), "{:?}", s.texts());
}

#[test]
fn settings_change_words_and_clock() {
    let mut s = open(delhi(), at(10, 0));
    s.resize(1040.0, 1080.0);
    s.ui_mut().almanac.settings_open = true;
    s.update();
    shot(&mut s, "settings.png");
    s.check();
    s.click("New moon (South, West)");
    assert!(s.shows("Margashirsha Krishna"));
    s.click("13:30");
    assert!(s.shows("07:11"));
    s.click("हिन्दी");
    s.click("ठीक है");
    // Months end at the full moon again, as most who read Hindi keep them.
    assert!(s.shows("गुरुवार") && s.shows("पौष कृष्ण"));
}

/// Adds one to the family page, as typed.
fn add(s: &mut Screen<ui::UiState, Clock>, kind: usize, name: &str, date: &str, time: &str) {
    let f = &mut s.ui_mut().almanac.family;
    f.add();
    f.pick_kind(kind);
    (f.name, f.date, f.time) = (name.into(), date.into(), time.into());
    f.save().unwrap();
    s.update();
}

/// Every page and dialog in every language, wide and narrow: nothing is cut
/// off, runs over or is missing. `LANGS=hi,ta` takes only some, for `SHOTS`:
/// all at once are too much for a graphics card.
#[test]
fn every_language_fits() {
    let pages = [
        ("day", 1180.0, 2300.0),
        ("eclipse", 1400.0, 2600.0),
        ("month", 860.0, 860.0),
        ("year", 2600.0, 8000.0),
        ("muhurat", 3000.0, 4500.0),
        ("family", 1100.0, 1400.0),
        ("degrees", 1100.0, 1200.0),
        ("ephemeris", 2200.0, 2200.0),
        ("hours", 1200.0, 1200.0),
        ("book", 1300.0, 1400.0),
        ("place", 860.0, 860.0),
        ("settings", 600.0, 600.0),
        ("share", 600.0, 600.0),
    ];
    let only = std::env::var("LANGS").unwrap_or_default();
    let wanted = |code: &&str| only.is_empty() || only.split(',').any(|l| l == *code);
    std::thread::scope(|t| {
        for lang in nitya_panchang::lang::codes().filter(wanted) {
            t.spawn(move || {
                let own_digits = Settings::parse(&format!("language = {lang}")).own_digits;
                let mut s = open(Settings { lang, own_digits, ..delhi() }, at(10, 0));
                add(&mut s, 0, "Asha", "24 12 1990", "14:30");
                add(&mut s, 1, "Mohan Lal", "3/5/2011", "");
                for (size, width) in [("wide", 1040.0), ("narrow", 400.0)] {
                    for (page, wide, narrow) in pages {
                        s.resize(width, if size == "wide" { wide } else { narrow });
                        let a = &mut s.ui_mut().almanac;
                        a.settings_open = page == "settings";
                        a.sharing = page == "share";
                        a.family.adding = false;
                        a.close_places();
                        a.today();
                        a.degrees.go_at(Default::default(), ui::Mode::Day);
                        a.open(["day", "month", "year", "muhurat", "family", "degrees"].iter().position(|p| *p == page).unwrap_or(0));
                        match page {
                            "place" => a.choose_place(),
                            "ephemeris" => {
                                a.open(5);
                                a.degrees.show_month();
                            }
                            "book" => {
                                a.open(5);
                                a.degrees.show_book();
                            }
                            "hours" => {
                                a.open(5);
                                a.degrees.show_hours();
                            }
                            "eclipse" => {
                                a.open(2);
                                a.pick_eclipse(1);
                            }
                            "family" => a.family.add(),
                            _ => {}
                        }
                        s.update();
                        shot(&mut s, &format!("{lang}-{page}-{size}.png"));
                        println!("{lang} {page} {size}");
                        s.check();
                    }
                }
            });
        }
    });
}

#[test]
fn numbers_are_in_the_digits_of_the_language() {
    let mut s = open(Settings { lang: "hi", own_digits: true, ..delhi() }, at(10, 0));
    s.resize(1040.0, 1180.0);
    for text in ["२४", "७:११ AM", "दिसंबर २०२६"] {
        assert!(s.shows(text), "{text} {:?}", s.texts());
    }
    for page in 0..6 {
        s.ui_mut().almanac.open(page);
        s.update();
        let plain: Vec<&str> = s.texts().into_iter().filter(|t| t.contains(|c: char| c.is_ascii_digit())).collect();
        assert!(plain.is_empty(), "{plain:?}");
    }
    // Typed in them, a point is still a point.
    s.ui_mut().almanac.open(0);
    s.ui_mut().almanac.choose_place();
    s.ui_mut().almanac.latitude = "२७.७".into();
    s.ui_mut().almanac.longitude = "८५.३".into();
    s.ui_mut().almanac.choose_point();
    s.update();
    assert!(s.shows("२७.७, ८५.३"), "{:?}", s.texts());
    s.ui_mut().almanac.settings_open = true;
    s.update();
    s.click("123");
    assert!(s.shows("27.7, 85.3") && s.shows("24"));
    s.click("বাংলা");
    assert!(s.shows("২৪"), "a language brings its own");
}

#[test]
fn the_year_can_be_searched_and_opens_a_day() {
    let mut s = open(delhi(), at(10, 0));
    s.resize(1040.0, 2600.0);
    s.click("Festivals");
    assert!(s.shows("2026") && s.shows("Diwali") && s.shows("Maha Shivaratri"));
    shot(&mut s, "year.png");
    s.check();
    s.ui_mut().almanac.year.search = "diw".into();
    s.ui_mut().almanac.year.find();
    s.update();
    assert!(s.shows("November") && !s.shows("Maha Shivaratri"));
    s.click("Diwali");
    assert_eq!(s.ui().almanac.month_year, "November 2026");
    assert!(s.shows("Sunday") && s.shows("8"));
    // English words find it in another language too.
    let mut s = open(Settings { lang: "ta", ..delhi() }, at(10, 0));
    s.ui_mut().almanac.open(2);
    s.ui_mut().almanac.year.search = "diwali".into();
    s.ui_mut().almanac.year.find();
    assert_eq!(s.ui().almanac.year.months.len(), 1);
    s.ui_mut().almanac.turn(1);
    assert_eq!(s.ui().almanac.year.title, "2027");
}

#[test]
fn finds_good_days() {
    let mut s = open(delhi(), at(10, 0));
    s.resize(1040.0, 2400.0);
    s.click("Muhurat");
    assert!(s.shows("December 2026 – February 2027") && s.shows("24 December – 14 January"), "{:?}", s.texts());
    shot(&mut s, "muhurat.png");
    s.check();
    s.click("New vehicle");
    assert!(!s.shows("24 December – 14 January"));
    let first = s.ui().almanac.muhurat.days[0].date.clone();
    s.click(&first);
    assert_eq!(s.ui().almanac.page, "day");
    s.ui_mut().almanac.open(3);
    s.ui_mut().almanac.turn(1);
    assert_eq!(s.ui().almanac.muhurat.title, "January 2027 – March 2027");
}

#[test]
fn keeps_the_family() {
    let mut s = open(delhi(), at(10, 0));
    s.resize(1040.0, 900.0);
    s.click("Family");
    s.click("Add a person");
    s.type_text("Asha");
    s.click("Save");
    assert!(s.shows("Write a name, a date like 24 12 1990 and a time like 14:30"));
    s.ui_mut().almanac.family.date = "24 12 1990".into();
    s.ui_mut().almanac.family.time = "2:30 pm".into();
    s.update();
    // Another place for the birth, and the panchang stays where it is.
    s.click_nth("New Delhi", 1);
    s.type_text("mumbai");
    s.click("Mumbai");
    assert_eq!((s.ui().almanac.place.as_str(), s.ui().almanac.family.place.as_str()), ("New Delhi", "Mumbai"));
    s.click("Save");
    assert!(s.shows("Asha") && s.shows("Pausha Shukla Saptami"), "{:?}", s.texts());
    add(&mut s, 1, "Mohan", "3/5/2011", "");
    shot(&mut s, "family.png");
    s.check();
    s.ui_mut().almanac.open(4);
    s.ui_mut().almanac.family.remove(0).unwrap();
    s.update();
    assert_eq!(s.ui().almanac.family.rows.len(), 2, "asks first");
    s.click("Remove");
    assert!(!s.shows("Asha") && s.shows("Mohan"));
}

#[test]
fn shows_the_degrees_of_a_month() {
    let mut s = open(delhi(), at(12, 0));
    s.resize(1040.0, 2000.0);
    s.click("Degrees");
    // One moment first, as astrology programs show it.
    assert!(s.ui().almanac.degrees.at_now && s.shows("24 December 2026, Thu") && s.shows("12:00 PM"));
    let row = |s: &Screen<ui::UiState, Clock>, i: usize| {
        let r = &s.ui().almanac.degrees.rows[i];
        (format!("{} {} {}", r.degree, r.sign, r.minutes), r.nakshatra.clone(), r.pada.clone(), r.retrograde)
    };
    // drikpanchang.com has 08° Dhan 12′ 22″, Mula 3; its ayanamsha is a little larger.
    assert_eq!(row(&s, 0), ("08° Dhanu 12′ 34″".into(), "Mula".into(), "pada 3".into(), false));
    assert_eq!(row(&s, 4).3, true);
    shot(&mut s, "degrees-day.png");
    s.check();
    s.click_nth("Month", 1);
    assert!(s.shows("December 2026") && s.shows("5:30 AM"));
    let there = |s: &Screen<ui::UiState, Clock>, day: usize, graha: usize| {
        let p = &s.ui().almanac.degrees.days[day - 1].places[graha];
        (p.sign.clone(), p.degree.clone(), p.retrograde)
    };
    shot(&mut s, "degrees.png");
    s.check();
    // drikpanchang.com, as in `people.rs`.
    s.ui_mut().almanac.degrees.time = "12:00 pm".into();
    s.ui_mut().almanac.degrees.typed();
    assert_eq!(there(&s, 24, 0), ("Dhanu".into(), "08°12′34″".into(), false));
    assert_eq!(there(&s, 24, 1), ("Mithuna".into(), "11°12′25″".into(), false));
    assert_eq!(there(&s, 24, 4), ("Simha".into(), "02°34′55″".into(), true));
    // A time that makes no sense changes nothing.
    s.ui_mut().almanac.degrees.time = "12:".into();
    s.ui_mut().almanac.degrees.typed();
    assert_eq!(there(&s, 24, 0).1, "08°12′34″");
    // The Sun enters Dhanu when the panchang says so.
    let dhanu = nitya_panchang::astro::Limb::SunSign.span(at(12, 0)).start;
    let all = ui::entries(at(0, 0) - 23.0 * 86_400.0, at(0, 0) + 8.0 * 86_400.0);
    let sun: Vec<_> = all.iter().filter(|e| e.1 == 0).collect();
    assert!(sun.len() == 1 && sun[0].2 == 8 && (sun[0].0 - dhanu).abs() < 2.0, "{all:?}");
    // drikpanchang.com's transits of late 2026 in New Delhi. Its Lahiri
    // ayanamsha is some 14 seconds of arc larger, which is 3 to 20 minutes for
    // these, so the places are compared.
    let found = ui::entries(at(0, 0) - 50.0 * 86_400.0, at(0, 0));
    for (graha, sign, days, hour, minute) in [
        (5, 5, 48, 0, 45),   // Venus, going back into Kanya on 6 November
        (2, 4, 42, 20, 30),  // Mars into Simha on the 12th
        (5, 6, 32, 17, 38),  // Venus into Tula on the 22nd
        (3, 7, 22, 17, 30),  // Mercury into Vrishchika on 2 December
        (3, 8, 2, 7, 42),    // and into Dhanu on the 22nd
    ] {
        let there = at(hour, minute) - f64::from(days) * 86_400.0;
        let ours = found.iter().find(|e| e.1 == graha && e.2 == sign).unwrap();
        assert!((ours.0 - there).abs() < 25.0 * 60.0, "{ours:?} {there}");
        let place = nitya_panchang::astro::grahas(there)[graha].longitude;
        let off = ((place + 15.0).rem_euclid(30.0) - 15.0).abs() * 3600.0;
        assert!(off < 20.0, "{off} seconds of arc");
    }
    // At the sunrise and sunset of each day.
    s.click("Sunrise");
    assert!(s.shows("7:11 AM") && s.ui().almanac.degrees.time.is_empty());
    shot(&mut s, "sunrise.png");
    s.check();
    let early = there(&s, 24, 1);
    s.click("Sunset");
    assert!(s.shows("5:30 PM") && there(&s, 24, 1) != early);
    s.ui_mut().almanac.turn(1);
    assert_eq!(s.ui().almanac.degrees.title, "January 2027");
    // A row opens its day, at its own sunset.
    s.ui_mut().almanac.degrees.pick(1);
    s.update();
    assert!(s.shows("2 January 2027, Sat") && s.shows("℞ retrograde") && s.ui().almanac.degrees.at_sunset);
    s.click("Now");
    assert!(s.shows("24 December 2026, Thu") && s.shows("08°") && s.ui().almanac.degrees.at_now);
}

/// New Delhi, 24 December 2026: sunrise 7:11 AM, sunset 5:30 PM.
#[test]
fn shows_the_degrees_of_every_hour() {
    let mut s = open(delhi(), at(12, 20));
    s.resize(1040.0, 1100.0);
    s.click("Degrees");
    s.click("Hourly");
    let d = &s.ui().almanac.degrees;
    let times: Vec<&str> = d.days.iter().map(|d| d.day.as_str()).collect();
    assert_eq!(times[..3], ["7:11 AM", "8:00 AM", "9:00 AM"]);
    assert_eq!(times[times.len() - 2..], ["5:00 PM", "5:30 PM"]);
    assert_eq!(times.len(), 12);
    let marked: Vec<&str> = d.days.iter().filter(|d| d.today).map(|d| d.day.as_str()).collect();
    assert_eq!(marked, ["12:00 PM"]);
    // At noon as in the other two tables.
    assert_eq!((d.days[5].places[0].degree.as_str(), d.days[5].places[1].degree.as_str()), ("08°12′34″", "11°12′25″"));
    assert!(s.shows("Sunrise") && s.shows("Sunset") && s.shows("24 December 2026, Thu"));
    shot(&mut s, "hours.png");
    s.check();
    s.ui_mut().almanac.turn(1);
    assert!(s.ui().almanac.degrees.title.starts_with("25 December") && s.ui().almanac.degrees.days.iter().all(|d| !d.today));
    // An hour opens in full.
    s.click("8:00 AM");
    let d = &s.ui().almanac.degrees;
    assert!(!d.hourly && d.rows.len() == 9 && d.time == "8:00 AM" && d.title.starts_with("25 December"));
    // Where the Sun doesn't set, still a day of hours.
    let north = Settings { lat: 69.65, lon: 18.96, zone: "Europe/Oslo".into(), ..delhi() };
    let mut s = open(north, at(12, 0));
    s.click("Degrees");
    s.click("Hourly");
    assert_eq!(s.ui().almanac.degrees.days.len(), 13);
}

/// Ashwina Shukla 2015 in Kashi, a page of the Hrishikesh Panchang. The table is
/// laid out like its own, but the numbers aren't compared: it counts by the old
/// rules, by which Jupiter is 2.5 degrees from where it is seen.
#[test]
fn shows_half_a_month_as_books_do() {
    let kashi = Settings { lat: 25.32, lon: 83.0, ..delhi() };
    let at_noon = nitya_panchang::panchang::Site { lat: 25.32, lon: 83.0, tz: jiff::tz::TimeZone::get("Asia/Kolkata").unwrap() };
    let mut s = open(kashi, at_noon.midnight(jiff::civil::date(2015, 10, 20)) + 43_200.0);
    s.resize(1040.0, 1100.0);
    s.click("Degrees");
    s.click("Book");
    shot(&mut s, "book.png");
    s.check();
    let days = &s.ui().almanac.degrees.days;
    let firsts: Vec<&str> = days.iter().map(|d| d.day.as_str()).collect();
    assert_eq!(firsts, [
        "1 Tue", "1 Wed", "2 Thu", "3 Fri", "4 Sat", "5 Sun", "6 Mon", "7 Tue", "8 Wed", "9 Thu", "10 Fri", "11 Sat", "13 Sun",
        "14 Mon", "15 Tue"
    ]);
    assert!(days.iter().all(|d| d.places.len() == 9) && days[7].today);
    assert_eq!((days[0].places[0].degree.as_str(), days[0].places[0].sign.as_str()), ("5-25-16-38", "Kanya"));
    // A row opens that sunrise in full.
    s.ui_mut().almanac.degrees.pick(0);
    let d = &s.ui().almanac.degrees;
    assert!(d.at_sunrise && d.title.starts_with("13 October 2015"));
    assert_eq!((d.rows[0].degree.as_str(), d.rows[0].minutes.as_str()), ("25°", "16′ 38″"));
    s.ui_mut().almanac.degrees.show_book();
    // The next half month begins on the day after.
    s.ui_mut().almanac.turn(1);
    assert!(s.ui().almanac.degrees.days[0].day.starts_with("1 ") && s.ui().almanac.degrees.title.contains("Krishna"));
    s.ui_mut().almanac.turn(-1);
    assert_eq!(s.ui().almanac.degrees.days.len(), 15);
}

/// In New Delhi, an eclipse of the Moon on 3 March 2026.
#[test]
fn shows_an_eclipse() {
    let on = |hour, minute| at(hour, minute) - 296.0 * 86_400.0;
    let mut s = open(delhi(), on(8, 0));
    s.resize(1040.0, 1500.0);
    assert!(s.shows("Partial Chandra Grahan") && s.shows("Sutak"));
    assert!(s.shows("9:39 AM – 6:47 PM") || s.shows("9:39 AM – 6:48 PM"));
    // Good until sutak, which nothing overrules.
    assert!(!s.ui().almanac.now_name.starts_with("Sutak"));
    shot(&mut s, "eclipse-day.png");
    s.check();
    let now = |hour, minute| {
        let s = open(delhi(), on(hour, minute));
        (s.ui().almanac.now_name.clone(), s.ui().almanac.now_worth)
    };
    assert_eq!(now(12, 0), ("Sutak: avoid new beginnings".into(), -1));
    assert_eq!(now(18, 35), ("Chandra Grahan: avoid new beginnings".into(), -1));
    assert!(!now(19, 0).0.contains("Grahan"));
    // The year has all four, and only this one in its month.
    s.click("Festivals");
    let y = &s.ui().almanac.year;
    let seen: Vec<bool> = y.eclipses.iter().map(|e| !e.time.is_empty()).collect();
    assert_eq!(seen, [false, true, false, false]);
    let named = |m: &ui::YearMonth| m.days.iter().filter(|d| d.name.contains("Grahan")).count();
    assert_eq!(y.months.iter().map(named).sum::<usize>(), 1);
    shot(&mut s, "eclipse-year.png");
    s.check();
    s.ui_mut().almanac.year.search = "grahan".into();
    s.ui_mut().almanac.year.find();
    assert_eq!((s.ui().almanac.year.months.len(), s.ui().almanac.year.eclipses.len()), (1, 4));
    // The one of 12 August is not for New Delhi.
    s.ui_mut().almanac.pick_eclipse(2);
    s.update();
    assert!(s.shows("Surya Grahan") && s.shows("Not visible from here, so there is no sutak"));
    s.ui_mut().almanac.today();
    s.click("Month");
    assert!(s.shows("Chandra Grahan"));
    shot(&mut s, "eclipse-month.png");
    s.check();
    let list = ui::Year::list(&nitya_panchang::voice::Voice::new(delhi(), None), 2026);
    let named: Vec<_> = list.iter().filter(|(_, n)| n.contains("Grahan")).collect();
    assert!(named.len() == 1 && named[0].1.starts_with("Partial Chandra Grahan 6:26 PM – 6:4"), "{named:?}");
}

#[test]
fn saves_a_calendar_file() {
    let folder = std::env::temp_dir().join(format!("drik-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut s = open(delhi(), at(10, 0));
    s.ui_mut().almanac.open(2);
    s.ui_mut().almanac.open_sharing();
    s.update();
    s.choose_files([folder.join("year")]);
    s.click("Calendar file");
    s.settle();
    let file = std::fs::read_to_string(folder.join("year.ics")).unwrap();
    assert!(file.contains("SUMMARY:Diwali") && file.contains("DTSTART;VALUE=DATE:20261108"));
    assert!(s.ui().almanac.saved.starts_with("Saved: "), "{}", s.ui().almanac.saved);
    // The family's, for ten years.
    add(&mut s, 0, "Asha", "24 12 1990", "14:30");
    s.ui_mut().almanac.open(4);
    s.update();
    s.choose_files([folder.join("family.ics")]);
    s.click("Calendar file");
    s.settle();
    let file = std::fs::read_to_string(folder.join("family.ics")).unwrap();
    assert_eq!(file.matches("SUMMARY:Asha (Birthday)").count(), 10);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn settings_survive_the_file_and_its_damage() {
    let changed = Settings {
        place: "Pune".into(),
        lat: 18.52,
        lon: 73.85,
        lang: "ta",
        amanta: true,
        own_digits: true,
        remind_rahu: true,
        ..delhi()
    };
    assert_eq!(Settings::parse(&changed.text()), changed);
    assert_eq!(Settings::parse(""), Settings::default());
    let bad = Settings::parse("place = X\nlatitude = 999\nlongitude = 3\nzone = Nowhere/No\nlanguage = maybe");
    assert_eq!(bad, Settings::default());
    // A file from when there were only English and Hindi.
    assert_eq!(Settings::parse("hindi = true").lang, "hi");
    assert_eq!(Settings::parse("hindi = false").lang, "en");
    assert!(Settings::parse("hindi = true").own_digits && !Settings::parse("language = ta").own_digits);
}

#[test]
fn survives_random_use() {
    std::thread::scope(|t| {
        for seed in 1..=4 {
            t.spawn(move || open(delhi(), at(10, 0)).monkey(seed, 150));
        }
    });
}

/// The pictures in the README, with `PICTURES=docs`. Needs a graphics driver.
#[test]
fn readme_pictures() {
    let Some(folder) = std::env::var_os("PICTURES").map(std::path::PathBuf::from) else {
        return;
    };
    let pictures = [
        ("day", "en", 0, ui::Mode::Day),
        ("month", "gu", 1, ui::Mode::Day),
        ("festivals", "en", 2, ui::Mode::Day),
        ("muhurat", "en", 3, ui::Mode::Day),
        ("degrees", "en", 5, ui::Mode::Day),
        ("book", "hi", 5, ui::Mode::Book),
        ("day-tamil", "ta", 0, ui::Mode::Day),
    ];
    for (name, lang, page, mode) in pictures {
        let own = Settings::parse(&format!("language = {lang}"));
        let mut s = open(Settings { lang, own_digits: own.own_digits, amanta: own.amanta, ..delhi() }, at(12, 30));
        s.resize(1040.0, if name.starts_with("day") { 1000.0 } else { 860.0 });
        let a = &mut s.ui_mut().almanac;
        a.degrees.go_at(Default::default(), mode);
        a.open(page);
        s.settle();
        s.screenshot(&ui::WINDOW, folder.join(format!("{name}.png"))).unwrap();
    }
}
