//! Reminders: a notice on the evening before a festival, a fast or a family
//! date, one before Rahu Kaal, and one before the sutak of an eclipse. A small process without a window,
//! `nitya-panchang --remind`, shows them, also while the app is closed. It
//! starts with the desktop, and ends when the reminders are turned off.
//!
//! Linux desktops only, for now.

use crate::astro::DAY;
use crate::eclipse::eclipses;
use crate::panchang::{Kept, kept};
use crate::people::{self, Person};
use crate::settings::{self, Settings};
use crate::voice::Voice;
use jiff::civil::Date;
use std::io::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

pub const POSSIBLE: bool = cfg!(target_os = "linux");

/// The hour of the evening notice, on the clock of the chosen place.
const EVENING: f64 = 18.0 * 3600.0;
const BEFORE_RAHU: f64 = 15.0 * 60.0;
const BEFORE_SUTAK: f64 = 3600.0;

#[derive(Clone, PartialEq, Debug)]
pub struct Notice {
    pub at: f64,
    /// From then on it is of no use, if the computer was asleep.
    pub until: f64,
    pub title: String,
    pub text: String,
}

/// The notices whose time comes after `after`, up to and at `now`, and that
/// are still of use at `now`.
pub fn due(voice: &Voice, people: &[Person], after: f64, now: f64) -> Vec<Notice> {
    let today = voice.site.local(now).date();
    let all = evening(voice, people, today).into_iter().chain(rahu(voice, today)).chain(sutak(voice, now));
    all.filter(|n| after < n.at && n.at <= now && now < n.until).collect()
}

/// About tomorrow.
fn evening(voice: &Voice, people: &[Person], today: Date) -> Option<Notice> {
    if !voice.set.remind_fasts {
        return None;
    }
    let tomorrow = today.saturating_add(jiff::Span::new().days(1));
    let told = |k: Kept| matches!(k, Kept::Festival(_) | Kept::Ekadashi(_) | Kept::Pradosh | Kept::Sankashti | Kept::Eclipse(_));
    let mut names: Vec<String> =
        kept(tomorrow, tomorrow, &voice.site).into_iter().filter(|k| told(k.1)).map(|k| voice.kept(k.1)).collect();
    let theirs = people.iter().filter(|p| p.next(tomorrow, &voice.site) == Some(tomorrow));
    names.extend(theirs.map(|p| format!("{} ({})", p.name, voice.name("kinds", p.kind as usize))));
    let midnight = voice.site.midnight(today);
    (!names.is_empty()).then(|| Notice {
        at: midnight + EVENING,
        until: voice.site.midnight(tomorrow),
        title: voice.fill("tomorrow", &[&names.join(", ")]),
        text: format!("{} {}", voice.weekday(tomorrow), voice.day_month(tomorrow)),
    })
}

fn rahu(voice: &Voice, today: Date) -> Option<Notice> {
    if !voice.set.remind_rahu {
        return None;
    }
    let sun = voice.site.sun(today);
    let slot = crate::panchang::rahu_kaal(today, sun);
    Some(Notice {
        at: slot.start - BEFORE_RAHU,
        until: slot.start,
        title: format!("{}{} {}", voice.name("timings", 2), voice.colon(), voice.slot(slot)),
        text: voice.name("worth", 0).into(),
    })
}

/// Of the next eclipse that can be seen: an hour before its sutak, which can
/// begin on the day before, and of use until it is over.
fn sutak(voice: &Voice, now: f64) -> Option<Notice> {
    if !voice.set.remind_fasts {
        return None;
    }
    let near = eclipses(now - DAY, now + 2.0 * DAY, &voice.site);
    let (e, seen, kept) = near.iter().find_map(|e| Some((e, e.seen?, e.kept()?)))?;
    let on = voice.site.local(kept.start).date();
    Some(Notice {
        at: kept.start - BEFORE_SUTAK,
        until: kept.end,
        title: format!("{}{} {}", voice.eclipse(e), voice.colon(), voice.slot_on(seen.slot, on)),
        text: format!("{}{} {}", voice.name("grahan_times", 2), voice.colon(), voice.slot_on(kept, on)),
    })
}

/// Shows a notice of the desktop.
fn show(notice: &Notice) -> Result<(), Error> {
    let status = Command::new("notify-send")
        .args(["--app-name=Nitya Panchang", "--icon=nitya-panchang", "--"])
        .args([&notice.title, &notice.text])
        .status()?;
    if status.success() { Ok(()) } else { Err(Error::other("notify-send failed")) }
}

/// What `--remind` does: once a minute, shows what is due, until the settings
/// say to stop. Ends at once if another one is running.
pub fn run() -> Result<(), Error> {
    let Some(file) = settings::file() else {
        return Ok(());
    };
    let beside = |name: &str| file.with_file_name(name);
    let lock = std::fs::File::create(beside("reminders.lock"))?;
    if lock.try_lock().is_err() {
        return Ok(());
    }
    // Remembers over a restart what was shown.
    let seen = beside("reminded.txt");
    let last = std::fs::read_to_string(&seen).ok().and_then(|t| t.trim().parse::<f64>().ok());
    let mut last = last.unwrap_or_else(|| Voice::default().now());
    let mut known: Option<(Vec<Option<std::time::SystemTime>>, Voice, Vec<Person>)> = None;
    loop {
        // Reads the files again only if they changed.
        let family = people_file(&file);
        let times: Vec<_> = [&file, &family].map(|f| f.metadata().and_then(|m| m.modified()).ok()).into();
        if known.as_ref().is_none_or(|k| k.0 != times) {
            known = Some((times, Voice::new(Settings::load(&file), None), people::load(&family)));
        }
        let Some((_, voice, people)) = &known else {
            return Ok(());
        };
        if !(voice.set.remind_fasts || voice.set.remind_rahu) {
            return Ok(());
        }
        let now = voice.now();
        for notice in due(voice, people, last, now) {
            if let Err(e) = show(&notice) {
                eprintln!("could not show a reminder: {e}");
            }
            settings::write(&seen, &format!("{now}\n"))?;
        }
        last = now;
        std::thread::sleep(Duration::from_secs(60));
    }
}

/// Where the family is kept: beside the settings.
pub fn people_file(settings: &Path) -> PathBuf {
    settings.with_file_name("people.txt")
}

/// Starts the reminders now and with the desktop, or stops both, as
/// `set` says. `settings` is the file it is saved in.
pub fn arrange(set: &Settings, settings: &Path) -> Result<(), Error> {
    if !POSSIBLE {
        return Ok(());
    }
    // `~/.config/autostart`: our own folder is in the same one.
    let Some(config) = settings.parent().and_then(Path::parent) else {
        return Ok(());
    };
    let entry = config.join("autostart/nitya-panchang-reminders.desktop");
    if !(set.remind_fasts || set.remind_rahu) {
        // The process sees it in the settings and ends by itself.
        return match std::fs::remove_file(entry) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let program = program(std::env::var_os("APPIMAGE"))?;
    let text = desktop_entry(&program);
    if std::fs::read_to_string(&entry).ok().as_deref() != Some(&text) {
        settings::write(&entry, &text)?;
    }
    let mut command = Command::new(program);
    command.arg("--remind").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // Not in the app's group, so that Ctrl+C in a terminal ends only the app.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command.spawn()?;
    Ok(())
}

/// The file to start again later. An AppImage runs from a folder that is gone
/// when it ends, and says in `APPIMAGE` where it is itself.
pub fn program(app_image: Option<std::ffi::OsString>) -> Result<PathBuf, Error> {
    match app_image.map(PathBuf::from) {
        Some(file) if file.is_file() => Ok(file),
        _ => std::env::current_exe(),
    }
}

fn desktop_entry(program: &Path) -> String {
    let mut path = String::new();
    for c in program.display().to_string().chars() {
        match c {
            // Once for the quotes and once for the file.
            '"' | '`' | '$' => path.extend(['\\', '\\', c]),
            '\\' => path += "\\\\\\\\",
            '%' => path += "%%",
            c => path.push(c),
        }
    }
    format!(
        "[Desktop Entry]\nType=Application\nName=Nitya Panchang reminders\nIcon=nitya-panchang\n\
         Exec=\"{path}\" --remind\nNoDisplay=true\n"
    )
}
