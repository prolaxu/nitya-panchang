// No console window beside the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("--remind") {
        return Ok(nitya_panchang::remind::run()?);
    }
    Ok(nitya_panchang::run()?)
}
