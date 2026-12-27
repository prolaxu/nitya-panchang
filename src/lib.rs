//! Nitya Panchang: the Hindu calendar of any place in the world, worked out
//! from the real places of the Sun and Moon.

pub mod astro;
pub mod eclipse;
pub mod lang;
pub mod muhurta;
pub mod names;
pub mod panchang;
pub mod places;
pub mod puja;
pub mod remind;
pub mod settings;
pub mod share;
pub mod typed;
pub mod voice;

pub mod ui {
    ruvi::include_ui!("app");
}

/// Keeps the time on screen right.
pub struct Clock;

impl ruvi::App<ui::UiState> for Clock {
    fn start(&mut self, ui: &mut ui::UiState, ctl: &mut ruvi::Control) {
        // A copy of the app that only draws a page, for `share`.
        if let Ok(view) = std::env::var(share::VIEW) {
            ui.almanac.print(&view);
            return;
        }
        ui.almanac.start_reminders();
        ctl.every(std::time::Duration::from_secs(20));
    }

    fn tick(&mut self, ui: &mut ui::UiState, _: &mut ruvi::Control) {
        ui.almanac.tick();
    }
}

pub fn run() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), Clock)
}
