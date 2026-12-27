//! Files made from a page, and the reminders.

use nitya_panchang::remind::due;
use nitya_panchang::settings::Settings;
use nitya_panchang::share::{Picture, calendar, save_page};
use nitya_panchang::voice::Voice;
use jiff::civil::date;

fn picture(width: usize, height: usize) -> Picture {
    // A dark panel of 80 rows, then 20 light ones, over and over.
    let row = |y: usize| {
        (0..width).flat_map(move |x| if y % 100 < 80 && x > 5 { [20, 30, x as u8] } else { [240, 240, 240] })
    };
    Picture { width, height, rgb: (0..height).flat_map(row).collect() }
}

fn count(pdf: &[u8], what: &str) -> usize {
    pdf.windows(what.len()).filter(|w| *w == what.as_bytes()).count()
}

#[test]
fn a_pdf_has_as_many_pages_as_it_takes() {
    assert_eq!(count(&picture(200, 250).pdf(), "/Type /Page "), 1);
    let long = picture(200, 1000).pdf();
    assert_eq!(count(&long, "/Type /Page "), 4);
    assert!(long.starts_with(b"%PDF-1.4") && long.ends_with(b"%%EOF\n"));
    if let Some(folder) = std::env::var_os("SHOTS") {
        std::fs::write(std::path::Path::new(&folder).join("long.pdf"), long).unwrap();
    }
}

#[test]
fn the_empty_end_is_cut_off() {
    let mut p = picture(50, 100);
    p.trim(8);
    assert_eq!((p.height, p.rgb.len()), (88, 88 * 50 * 3));
}

/// With a stand-in for the app that fails the first time.
#[cfg(unix)]
#[test]
fn a_page_is_drawn_again_if_it_fails() {
    use std::os::unix::fs::PermissionsExt;
    let folder = std::env::temp_dir().join(format!("drik-draw-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let (app, page, saved) = (folder.join("app"), folder.join("page.png"), folder.join("a page.pdf"));
    picture(60, 90).save(&page).unwrap();
    let f = folder.display();
    let script = format!("#!/bin/sh\n[ -e {f}/once ] || {{ touch {f}/once; exit 1; }}\ncp {f}/page.png \"$RUVI_SNAPSHOT\"\n");
    std::fs::write(&app, script).unwrap();
    std::fs::set_permissions(&app, std::fs::Permissions::from_mode(0o755)).unwrap();
    save_page(&app, "day", true, &saved).unwrap();
    assert!(std::fs::read(&saved).unwrap().starts_with(b"%PDF"));
    assert!(save_page(&folder.join("nothing"), "day", true, &saved).is_err());
    std::fs::remove_dir_all(folder).unwrap();
}

/// The real app draws every page. Needs a graphics driver, so only with
/// `SHOTS=folder`, where it leaves them.
#[test]
fn saves_every_page() {
    let Some(folder) = std::env::var_os("SHOTS").map(std::path::PathBuf::from) else {
        return;
    };
    let app = std::path::Path::new(env!("CARGO_BIN_EXE_nitya-panchang"));
    // One after the other, as in the app: a file each time.
    for (page, mode, end, full) in [
        ("day", "month", "png", 7800),
        ("month", "month", "pdf", 7800),
        ("year", "month", "png", 8100),
        ("year", "month", "pdf", 8100),
        ("muhurat", "month", "pdf", 7800),
        ("degrees", "month", "png", 7800),
        ("degrees", "book", "png", 7800),
    ] {
        // 2026 has an extra month, and with it the most fasts.
        let view = format!("{page} 2026-11-08 2026-11-01 2026 2027-01-01 0 2026-12-01 05:30:00 {mode}");
        let file = folder.join(format!("saved-{page}-{mode}.{end}"));
        save_page(app, &view, end == "pdf", &file).unwrap();
        assert!(std::fs::metadata(&file).unwrap().len() > 10_000);
        // Room left at the end was cut off, so nothing was below it.
        if end == "png" {
            let height = Picture::open(&file).unwrap().height;
            assert!(height < full - 40, "{page} {mode}: {height}");
        }
    }
}

#[test]
fn a_calendar_file_keeps_to_the_rules() {
    let long = "महाशिवरात्रि, ".repeat(9);
    let days = [(date(2026, 12, 31), "A; b, c".to_string()), (date(2026, 12, 31), long)];
    let file = String::from_utf8(calendar("Test", &days, 0.0)).unwrap();
    assert!(file.contains("DTSTART;VALUE=DATE:20261231\r\nDTEND;VALUE=DATE:20270101\r\nSUMMARY:A\\; b\\, c\r\n"));
    assert!(file.split("\r\n").all(|l| l.len() <= 75), "lines of at most 75 bytes");
    assert_eq!(file.matches('\n').count(), file.matches("\r\n").count());
    let ids: std::collections::HashSet<_> = file.lines().filter(|l| l.starts_with("UID")).collect();
    assert_eq!(ids.len(), 2);
}

/// The clock of New Delhi on a day of December 2026.
fn at(day: i64, hour: i64, minute: i64) -> f64 {
    (1_798_050_600 + (day - 24) * 86_400 + hour * 3600 + minute * 60) as f64
}

#[test]
fn reminders_come_once_and_in_time() {
    let set = Settings { lang: "en", remind_fasts: true, remind_rahu: true, ..Settings::parse("own_digits = false") };
    let voice = Voice::new(set, None);
    // Mokshada Ekadashi is on the 20th.
    let told = due(&voice, at(19, 17, 59), at(19, 18, 0));
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!((told[0].title.as_str(), told[0].text.as_str()), ("Tomorrow: Mokshada Ekadashi", "Sunday 20 December"));
    assert!(due(&voice, at(19, 18, 0), at(19, 18, 1)).is_empty(), "only once");
    assert_eq!(due(&voice, at(18, 9, 0), at(19, 22, 0)).len(), 1, "the computer was off at six");
    assert!(due(&voice, at(19, 9, 0), at(20, 6, 0)).is_empty(), "too late");
    // Rahu Kaal of Thursday is 1:38 to 2:55 PM.
    assert!(due(&voice, at(24, 13, 0), at(24, 13, 20)).is_empty());
    let told = due(&voice, at(24, 13, 0), at(24, 13, 25));
    assert_eq!(told[0].title, "Rahu Kaal: 1:38 PM – 2:55 PM");
    let off = Voice::new(Settings { remind_fasts: false, remind_rahu: false, ..voice.set.clone() }, None);
    assert!(due(&off, at(19, 9, 0), at(19, 18, 5)).is_empty());

    // 3 March 2026: sutak from 9:39 AM, told the evening before too.
    let on = |hour, minute| at(24 - 296, hour, minute);
    let told = due(&voice, on(-6, -1), on(-6, 1));
    assert!(told.len() == 1 && told[0].title.contains("Chandra Grahan"), "{told:?}");
    assert!(due(&voice, on(7, 0), on(8, 30)).is_empty());
    let told = due(&voice, on(8, 30), on(8, 45));
    assert!(told.len() == 1 && told[0].title.starts_with("Partial Chandra Grahan: 6:26 PM – 6:4"), "{told:?}");
    assert!(told[0].text.starts_with("Sutak: 9:39 AM – 6:4"), "{told:?}");
    assert!(due(&voice, on(8, 45), on(9, 0)).is_empty(), "only once");
    // On most days there is nothing to find, and that has to be quick.
    let begin = std::time::Instant::now();
    (0..100).for_each(|i| drop(due(&voice, on(9, i), on(9, i))));
    println!("one look takes {:?}", begin.elapsed() / 100);
}

#[test]
fn an_app_image_starts_itself_again() {
    let file = std::env::temp_dir().join(format!("nitya-{}.AppImage", std::process::id()));
    std::fs::write(&file, "").unwrap();
    assert_eq!(nitya_panchang::remind::program(Some(file.clone().into())).unwrap(), file);
    std::fs::remove_file(&file).unwrap();
    let own = std::env::current_exe().unwrap();
    assert_eq!(nitya_panchang::remind::program(Some(file.into())).unwrap(), own, "it is gone");
    assert_eq!(nitya_panchang::remind::program(None).unwrap(), own);
}
