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
        look: ruvi::theme::Mode::Light,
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
    s.resize(1040.0, 1100.0);
    s.click("Month");
    assert!(s.shows("December 2026") && s.shows("Margashirsha – Pausha"));
    assert!(s.shows("Mokshada Ekadashi"));
    // The full moon comes and goes between two sunrises, the 23rd's and 24th's.
    assert_eq!(s.ui().almanac.weeks[3].days[3].note, "Purnima");
    shot(&mut s, "month.png");
    s.check();
    // A click shows the day in short, and from there all of it.
    s.click("Mokshada Ekadashi");
    shot(&mut s, "glance.png");
    assert!(s.ui().almanac.page == "month" && s.shows("20 December 2026"), "{:?}", s.texts());
    assert!(s.shows("Margashirsha Shukla"));
    // All five limbs, with what the day's own page says of them.
    let limbs = |rows: &[ui::LimbRow]| -> Vec<(String, Vec<(String, String)>)> {
        rows.iter().map(|l| (l.label.clone(), l.parts.iter().map(|p| (p.name.clone(), p.until.clone())).collect())).collect()
    };
    let short = limbs(&s.ui().almanac.glance.limbs);
    let labels: Vec<_> = short.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(labels, ["Tithi", "Vara", "Nakshatra", "Yoga", "Karana"]);
    assert_eq!(short[1].1, [("Sunday".to_string(), String::new())]);
    for (label, parts) in &short {
        assert!(s.shows(label) && parts.iter().all(|(name, _)| s.shows(name)), "{label} {:?}", s.texts());
    }
    assert!(s.shows("Mokshada Ekadashi: break the fast") && s.shows("Mon 7:09 AM – 9:13 AM"), "{:?}", s.texts());
    shot(&mut s, "glance.png");
    s.check();
    s.press(ruvi::NamedKey::ArrowRight);
    assert!(s.shows("21 December 2026") && s.ui().almanac.grid_title == "December 2026");
    s.click("Done");
    assert!(!s.ui().almanac.glance.open && s.ui().almanac.page == "month");
    s.click("Mokshada Ekadashi");
    // In the smallest window it scrolls to its buttons.
    s.resize(400.0, 600.0);
    shot(&mut s, "glance-small.png");
    s.check();
    s.click("See the whole day");
    s.resize(1040.0, 1100.0);
    let mut whole = limbs(&s.ui().almanac.limbs);
    whole.insert(1, short[1].clone());
    assert_eq!(short, whole);
    assert!(s.ui().almanac.page == "day" && !s.ui().almanac.glance.open);
    assert!(s.shows("Sunday") && s.shows("Margashirsha Shukla"));
    // On into the next month, which comes along behind it.
    s.ui_mut().almanac.open_month();
    s.ui_mut().almanac.pick(4, 4);
    s.ui_mut().almanac.glance_on(1);
    s.update();
    assert!(s.shows("1 January 2027") && s.ui().almanac.grid_title == "January 2027");
    s.ui_mut().almanac.close_glance();
    s.ui_mut().almanac.today();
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

/// Every tithi of a month has a place in it, also one that no sunrise sees,
/// with the end that the day's own page gives, and in a narrow window too.
#[test]
fn the_month_has_every_tithi() {
    let mut s = open(delhi(), at(10, 0));
    s.ui_mut().almanac.open(1);
    for _ in 0..13 {
        s.ui_mut().almanac.step_month(-1);
        let a = &s.ui().almanac;
        let days: Vec<_> = a.weeks.iter().flat_map(|w| &w.days).filter(|d| !d.day.is_empty()).collect();
        for pair in days.windows(2) {
            let steps = (pair[1].phase + 30 - pair[0].phase) % 30;
            assert_eq!(steps == 2, !pair[0].skipped.is_empty(), "{} {}", a.grid_title, pair[0].day);
            assert!(steps <= 2, "{} {}: {steps}", a.grid_title, pair[0].day);
        }
    }
    s.ui_mut().almanac.this_month();
    for (width, height) in [(1040.0, 1100.0), (800.0, 1300.0), (400.0, 2900.0)] {
        s.resize(width, height);
        // The 20th, Ekadashi, and the full moon that comes and goes on the 23rd.
        for text in ["Ekadashi", "until 8:15 PM", "Mokshada Ekadashi", "Pradosh Vrat", "Sankashti Chaturthi", "Purnima until 6:58 AM Thu"] {
            assert!(s.shows(text), "{width}: {text} {:?}", s.texts());
        }
        shot(&mut s, &format!("month-{width}.png"));
        s.check();
    }
}

/// Every page and dialog in every language, wide and narrow: nothing is cut
/// off, runs over or is missing. `LANGS=hi,ta` takes only some, for `SHOTS`:
/// all at once are too much for a graphics card.
#[test]
fn every_language_fits() {
    let pages = [
        ("day", 1180.0, 2300.0),
        ("eclipse", 1400.0, 2600.0),
        ("month", 1300.0, 2900.0),
        ("year", 4600.0, 11000.0),
        ("muhurat", 3000.0, 4500.0),
        ("degrees", 1200.0, 2100.0),
        ("ephemeris", 2200.0, 2200.0),
        ("book", 1400.0, 1600.0),
        ("place", 860.0, 860.0),
        ("settings", 680.0, 720.0),
        ("fast", 1180.0, 2400.0),
        ("date", 700.0, 700.0),
        ("glance", 1300.0, 2900.0),
        ("glance-eclipse", 4600.0, 11000.0),
        ("glance-good", 3000.0, 4500.0),
        ("share", 600.0, 600.0),
    ];
    let only = std::env::var("LANGS").unwrap_or_default();
    let wanted = |code: &&str| only.is_empty() || only.split(',').any(|l| l == *code);
    std::thread::scope(|t| {
        for lang in nitya_panchang::lang::codes().filter(wanted) {
            t.spawn(move || {
                let own_digits = Settings::parse(&format!("language = {lang}")).own_digits;
                let mut s = open(Settings { lang, own_digits, ..delhi() }, at(10, 0));
                for (size, width) in [("wide", 1040.0), ("narrow", 400.0)] {
                    for (page, wide, narrow) in pages {
                        s.resize(width, if size == "wide" { wide } else { narrow });
                        let a = &mut s.ui_mut().almanac;
                        a.settings_open = page == "settings";
                        a.sharing = page == "share";
                        a.close_places();
                        a.close_dates();
                        a.close_glance();
                        a.today();
                        a.degrees.go_at(Default::default(), ui::Mode::Day);
                        a.open(["day", "month", "year", "muhurat", "degrees"].iter().position(|p| *p == page).unwrap_or(0));
                        match page {
                            "place" => a.choose_place(),
                            "date" => a.choose_date(),
                            // The 20th, an Ekadashi.
                            "glance" => {
                                a.open(1);
                                a.pick(3, 0);
                            }
                            // Diwali has the longest names.
                            "fast" => (0..46).for_each(|_| a.step(-1)),
                            "ephemeris" => {
                                a.open(4);
                                a.degrees.show_month();
                            }
                            "book" => {
                                a.open(4);
                                a.degrees.show_book();
                            }
                            "eclipse" => {
                                a.open(2);
                                a.pick_eclipse(1);
                                a.open_glance();
                            }
                            "glance-eclipse" => {
                                a.open(2);
                                a.pick_eclipse(1);
                            }
                            "glance-good" => {
                                a.open(3);
                                a.pick_good(0);
                            }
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

/// Every page in dark colors, with text that can be read.
#[test]
fn dark_colors_can_be_read() {
    let mut s = open(Settings { look: ruvi::theme::Mode::Dark, ..delhi() }, at(10, 0));
    assert!(ruvi::theme::is_dark());
    for (size, width, height) in [("wide", 1040.0, 1180.0), ("narrow", 400.0, 2400.0)] {
        s.resize(width, height);
        for (page, name) in ["day", "month", "year", "muhurat", "degrees"].iter().enumerate() {
            s.ui_mut().almanac.open(page);
            s.update();
            shot(&mut s, &format!("dark-{name}-{size}.png"));
            s.check();
        }
        s.ui_mut().almanac.degrees.show_book();
        s.update();
        shot(&mut s, &format!("dark-book-{size}.png"));
        s.check();
        s.ui_mut().almanac.degrees.show_day();
        s.ui_mut().almanac.open(0);
        s.ui_mut().almanac.choose_date();
        s.update();
        shot(&mut s, &format!("dark-date-{size}.png"));
        s.check();
        s.ui_mut().almanac.close_dates();
        s.ui_mut().almanac.open_month();
        s.ui_mut().almanac.pick(3, 0);
        s.update();
        shot(&mut s, &format!("dark-glance-{size}.png"));
        s.check();
        s.ui_mut().almanac.open(0);
        s.ui_mut().almanac.settings_open = true;
        s.update();
        shot(&mut s, &format!("dark-settings-{size}.png"));
        s.check();
        s.ui_mut().almanac.settings_open = false;
    }
    s.ui_mut().almanac.settings_open = true;
    s.update();
    s.click("Light");
    assert!(!ruvi::theme::is_dark());
    s.click("Dark");
    assert!(ruvi::theme::is_dark());
    // Paper stays white.
    s.ui_mut().almanac.print("");
    assert!(!ruvi::theme::is_dark());
}

#[test]
fn goes_to_any_date() {
    let mut s = open(delhi(), at(10, 0));
    s.resize(1040.0, 1300.0);
    s.click("December 2026");
    assert!(s.shows("Go to a date"));
    s.type_text("8/11/2026");
    assert_eq!(s.ui().almanac.dates_title, "November 2026", "it follows what is typed");
    shot(&mut s, "date.png");
    s.check();
    s.press(ruvi::NamedKey::Enter);
    assert!(!s.ui().almanac.dating && s.shows("November 2026") && s.shows("Sunday"));
    assert!(s.shows("Diwali: Lakshmi Puja") && s.shows("5:55 PM – 7:51 PM"), "{:?}", s.texts());

    s.click("November 2026");
    s.type_text("99/99");
    s.press(ruvi::NamedKey::Enter);
    assert!(s.ui().almanac.dating && s.shows("Date: day month year, 1900 – 2100"));
    s.ui_mut().almanac.step_dates(12);
    s.update();
    assert!(s.shows("November 2027"));
    // The 1st is a Monday.
    s.ui_mut().almanac.pick_date(0, 1);
    s.update();
    assert!(!s.ui().almanac.dating && s.shows("November 2027") && s.shows("Monday"));
    s.ui_mut().almanac.choose_date();
    s.ui_mut().almanac.go_to_now();
    s.update();
    assert!(s.ui().almanac.is_today && s.shows("Thursday"));
}

#[test]
fn says_when_a_fast_is_broken() {
    let mut s = open(delhi(), at(10, 0));
    s.resize(1040.0, 1300.0);
    assert!(!s.shows("Fast and puja times"), "nothing is kept on the 24th");
    // Mokshada Ekadashi is on the 20th.
    s.ui_mut().almanac.step(-4);
    s.update();
    assert!(s.shows("Mokshada Ekadashi: break the fast") && s.shows("Mon 7:09 AM – 9:13 AM"), "{:?}", s.texts());
    s.ui_mut().almanac.step(1);
    s.update();
    assert!(s.shows("Mokshada Ekadashi: break the fast") && s.shows("7:09 AM – 9:13 AM"), "{:?}", s.texts());
    // The first half of the full moon's tithi, on the 23rd, is Bhadra.
    s.ui_mut().almanac.step(2);
    s.update();
    assert_eq!(s.count("Vishti (Bhadra)"), 2, "as a karana and as a time to avoid");
    // Sankashti Chaturthi, on the 26th.
    s.ui_mut().almanac.step(3);
    s.update();
    assert!(s.shows("Sankashti Chaturthi: moonrise"), "{:?}", s.texts());
    shot(&mut s, "fast.png");
    s.check();
}

/// A coming festival opens the same dialog, over the day's page.
#[test]
fn a_coming_day_is_shown_in_short() {
    let mut s = open(delhi(), at(10, 0));
    s.click("Sankashti Chaturthi");
    let a = &s.ui().almanac;
    assert!(a.glance.open && a.is_today && a.page == "day");
    assert!(s.shows("26 December 2026") && s.shows("Sankashti Chaturthi: moonrise"), "{:?}", s.texts());
    s.check();
    s.click("See the whole day");
    assert!(!s.ui().almanac.glance.open && !s.ui().almanac.is_today && s.shows("Saturday"));
}

/// In a narrow window what holds now is above the festivals, and only once.
#[test]
fn now_comes_first() {
    let mut s = open(delhi(), at(10, 0));
    for width in [1040.0, 400.0] {
        s.resize(width, 2300.0);
        assert_eq!(s.count("Udveg: avoid new beginnings"), 1, "{width}");
    }
    let texts = s.texts();
    let place = |t: &str| texts.iter().position(|x| *x == t).unwrap();
    assert!(place("Udveg: avoid new beginnings") < place("Coming festivals and fasts"));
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
    // The next festival first, then the months to come, then those that are over.
    let y = &s.ui().almanac.year;
    assert_eq!((y.next_name.as_str(), y.next_left.as_str()), ("Vasant Panchami", "49 days"));
    let order: Vec<_> = y.months.iter().map(|m| m.name.as_str()).collect();
    assert_eq!((order[0], order[1], order.len()), ("December", "January", 12));
    assert!(y.months[1].earlier && s.count("Earlier this year") == 1);
    // All of a day in one tile, the festival by its name.
    let march = y.months.iter().find(|m| m.name == "March").unwrap();
    let third: Vec<_> = march.days.iter().filter(|d| d.day == "3").collect();
    assert_eq!(third.len(), 1);
    assert_eq!((third[0].name.as_str(), third[0].also.as_str()), ("Holika Dahan (Holi next day)", "Chandra Grahan  ·  Purnima"));
    s.click("Vasant Panchami");
    assert!(s.ui().almanac.glance.open && s.shows("11 February 2027"), "{:?}", s.texts());
    s.click("Done");
    // One kind only.
    s.click("Ekadashi");
    let y = &s.ui().almanac.year;
    assert!(y.next_name.is_empty() && y.eclipses.is_empty());
    assert!(y.months.iter().flat_map(|m| &m.days).all(|d| d.ekadashi && d.name.ends_with("Ekadashi")));
    s.click("Eclipses");
    assert_eq!((s.ui().almanac.year.months.len(), s.ui().almanac.year.eclipses.len()), (0, 4));
    s.click("All");
    s.ui_mut().almanac.year.step(1);
    s.update();
    let y = &s.ui().almanac.year;
    assert!(y.months[0].name == "January" && y.next_name.is_empty() && y.months.iter().all(|m| !m.earlier));
    s.ui_mut().almanac.year.step(-1);
    s.ui_mut().almanac.year.search = "diw".into();
    s.ui_mut().almanac.year.find();
    s.update();
    assert!(s.shows("November") && !s.shows("Maha Shivaratri"));
    s.click("Diwali");
    assert!(s.ui().almanac.page == "year" && s.shows("8 November 2026") && s.shows("Diwali: Lakshmi Puja"), "{:?}", s.texts());
    s.click("See the whole day");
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
    let (first, time) = (s.ui().almanac.muhurat.days[0].date.clone(), s.ui().almanac.muhurat.days[0].time.clone());
    s.click(&first);
    // It says what the day is good for, and when; the day after is not.
    assert_eq!((s.ui().almanac.page.as_str(), s.ui().almanac.glance.good.as_str()), ("muhurat", "New vehicle"));
    assert!(s.ui().almanac.glance.good_time == time && s.count(&time) == 2, "{:?}", s.texts());
    shot(&mut s, "glance-good.png");
    s.check();
    s.press(ruvi::NamedKey::ArrowRight);
    assert!(s.ui().almanac.glance.good.is_empty() && s.ui().almanac.glance.open);
    s.click("See the whole day");
    assert_eq!(s.ui().almanac.page, "day");
    s.ui_mut().almanac.open(3);
    s.ui_mut().almanac.turn(1);
    assert_eq!(s.ui().almanac.muhurat.title, "January 2027 – March 2027");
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
    // drikpanchang.com, as in `grahas.rs`.
    s.ui_mut().almanac.degrees.time = "12:00 pm".into();
    s.ui_mut().almanac.degrees.typed();
    assert_eq!(there(&s, 24, 0), ("Dhanu".into(), "08°12′".into(), false));
    assert_eq!(there(&s, 24, 1), ("Mithuna".into(), "11°12′".into(), false));
    assert_eq!(there(&s, 24, 4), ("Simha".into(), "02°34′".into(), true));
    // A time that makes no sense changes nothing.
    s.ui_mut().almanac.degrees.time = "12:".into();
    s.ui_mut().almanac.degrees.typed();
    assert_eq!(there(&s, 24, 0).1, "08°12′");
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

/// The chart of a moment and the lagnas of its day.
#[test]
fn shows_a_chart_and_the_lagnas() {
    let mut s = open(delhi(), at(12, 0));
    s.resize(1040.0, 1200.0);
    s.click("Degrees");
    shot(&mut s, "degrees-day.png");
    s.check();
    let d = &s.ui().almanac.degrees;
    // Meena rises, so the Sun in Dhanu is in the tenth house.
    let houses: Vec<_> = d.houses.iter().map(|h| (h.sign.as_str(), h.grahas.as_str())).collect();
    assert_eq!((houses[0], houses[9]), (("12", "Sa"), ("9", "Su Me")));
    assert_eq!(houses.iter().map(|h| h.1.split_whitespace().count()).sum::<usize>(), 9);
    let lagnas: Vec<_> = d.lagnas.iter().map(|l| (l.sign.as_str(), l.begins.as_str())).collect();
    assert_eq!((lagnas[0], lagnas[11]), (("Makara", "8:44 AM"), ("Dhanu", "6:36 AM Fri")));
    let rising: Vec<_> = d.lagnas.iter().filter(|l| l.rising).map(|l| l.sign.as_str()).collect();
    assert_eq!(rising, ["Meena"]);
    // Too far north for lagnas there is still the rest.
    let mut s = open(Settings { lat: 69.65, lon: 18.96, zone: "Europe/Oslo".into(), ..delhi() }, at(12, 0));
    s.click("Degrees");
    let d = &s.ui().almanac.degrees;
    assert!(d.rows.len() == 9 && d.lagnas.is_empty() && d.houses.is_empty());
    s.ui_mut().almanac.degrees.show_book();
    assert!(s.ui().almanac.degrees.patro.len() > 12);
}

/// Half a month on a page, as in the printed panchangs, with normal dates.
#[test]
fn shows_the_panchang_of_half_a_month() {
    let mut s = open(delhi(), at(10, 0));
    s.resize(1040.0, 1200.0);
    s.click("Degrees");
    s.click("Panchang");
    shot(&mut s, "patro.png");
    s.check();
    let d = &s.ui().almanac.degrees;
    assert!(d.title.starts_with("Pausha Krishna") && d.patro.len() == 15 && d.rows.is_empty() && d.houses.is_empty());
    let day = d.patro.iter().find(|d| d.day == "24 Thu").unwrap();
    let cells: Vec<_> = day.cells.iter().map(|c| (c.parts[0].name.as_str(), c.parts[0].end.as_str())).collect();
    assert!(day.today && day.date == "December");
    assert_eq!(cells, [
        ("Pratipada", "until 3:08 AM Fri"),
        ("Ardra", "until 1:47 AM Fri"),
        ("Shukla", "until 12:51 PM"),
        ("Balava", "until 5:02 PM"),
        ("Mithuna", ""),
        ("↑ 7:11 AM", "↓ 5:30 PM"),
    ]);
    // A nakshatra that lasts past the next sunrise.
    let last = &d.patro[14].cells[1].parts;
    assert!(last.len() == 1 && last[0].name == "Purva Ashadha" && last[0].end.ends_with("Fri"), "{}", last[0].end);
    let ekadashi = d.patro.iter().find(|d| d.kept.contains("Saphala Ekadashi")).unwrap();
    assert_eq!(ekadashi.day, "3 Sun");
    assert!(d.patro.iter().any(|d| d.bhadra.starts_with("Vishti (Bhadra): ")));
    // A row shows the day in short.
    s.ui_mut().almanac.pick_patro(0);
    assert!(s.ui().almanac.glance.open && s.ui().almanac.page == "degrees");
    s.ui_mut().almanac.close_glance();
    // The next half month begins on the day after.
    s.ui_mut().almanac.turn(1);
    let d = &s.ui().almanac.degrees;
    assert!(d.title.starts_with("Pausha Shukla") && d.patro[0].day == "8 Fri", "{} {}", d.title, d.patro[0].day);
    s.ui_mut().almanac.turn(-1);
    assert_eq!(s.ui().almanac.degrees.patro[0].day, "24 Thu");
}

/// The days of Ashwina Shukla 2015 in Kashi, as in the Hrishikesh Panchang.
#[test]
fn half_a_month_has_the_days_of_a_book() {
    let kashi = Settings { lat: 25.32, lon: 83.0, ..delhi() };
    let site = nitya_panchang::panchang::Site { lat: 25.32, lon: 83.0, tz: jiff::tz::TimeZone::get("Asia/Kolkata").unwrap() };
    let mut s = open(kashi, site.midnight(jiff::civil::date(2015, 10, 20)) + 43_200.0);
    s.click("Degrees");
    s.click("Panchang");
    let d = &s.ui().almanac.degrees;
    assert!(d.title.starts_with("Ashwina Shukla") && d.patro[7].today, "{}", d.title);
    let tithis: Vec<&str> = d.patro.iter().map(|d| d.cells[0].parts[0].name.as_str()).collect();
    // The first is on two days, and the twelfth on none.
    assert_eq!(tithis, [
        "Pratipada", "Pratipada", "Dwitiya", "Tritiya", "Chaturthi", "Panchami", "Shashthi", "Saptami", "Ashtami", "Navami",
        "Dashami", "Ekadashi", "Trayodashi", "Chaturdashi", "Purnima"
    ]);
    assert_eq!((d.patro[0].day.as_str(), d.patro[14].day.as_str()), ("13 Tue", "27 Tue"));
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
    let named = |m: &ui::YearMonth| m.days.iter().filter(|d| (d.name.clone() + &d.also).contains("Grahan")).count();
    assert_eq!(y.months.iter().map(named).sum::<usize>(), 1);
    shot(&mut s, "eclipse-year.png");
    s.check();
    s.ui_mut().almanac.year.search = "grahan".into();
    s.ui_mut().almanac.year.find();
    assert_eq!((s.ui().almanac.year.months.len(), s.ui().almanac.year.eclipses.len()), (1, 4));
    // The one of 12 August is not for New Delhi.
    s.ui_mut().almanac.pick_eclipse(2);
    s.update();
    assert_eq!((s.ui().almanac.glance.eclipse.as_str(), s.ui().almanac.glance.eclipse_time.as_str()), ("Surya Grahan", ""));
    s.ui_mut().almanac.pick_eclipse(1);
    s.update();
    assert!(s.ui().almanac.glance.sutak.starts_with("Sutak: 9:39 AM – 6:4"), "{}", s.ui().almanac.glance.sutak);
    assert!(s.ui().almanac.glance.kept.iter().all(|k| !k.name.contains("Grahan")), "said once");
    shot(&mut s, "glance-eclipse.png");
    s.check();
    s.ui_mut().almanac.pick_eclipse(2);
    s.click("See the whole day");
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
        look: ruvi::theme::Mode::Dark,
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

/// The picture in the README, with `PICTURES=docs`. Needs a graphics driver.
#[test]
fn readme_picture() {
    let Some(folder) = std::env::var_os("PICTURES").map(std::path::PathBuf::from) else {
        return;
    };
    let mut s = open(delhi(), at(12, 30));
    s.resize(1040.0, 1000.0);
    s.settle();
    s.screenshot(&ui::WINDOW, folder.join("day.png")).unwrap();
}
