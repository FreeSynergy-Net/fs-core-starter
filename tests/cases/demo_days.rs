//! The day names and the desktop time of the demo window (SAMPLE: English and German only).
//!
//! Pattern: Table (the day names) and two small readers of the desktop.

use fs_module_clock_window::Instant;

/// The weekday names of the two languages of the demo, Monday first. The clock window formats day names through the person's language
/// later; until then the host words the day (SAMPLE: English and German only).
const DAYS: [(&str, [&str; 7]); 2] = [
    (
        "en",
        [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ],
    ),
    (
        "de",
        [
            "Montag",
            "Dienstag",
            "Mittwoch",
            "Donnerstag",
            "Freitag",
            "Samstag",
            "Sonntag",
        ],
    ),
];

/// The language of the desktop for the demo: `de` when `LANG` says German, else `en`.
pub fn desktop_language() -> &'static str {
    let lang = std::env::var("LANG").unwrap_or_default();
    if lang.starts_with("de") { "de" } else { "en" }
}

/// The time and the day of the desktop as `HH:MM` and the day name in the language of the demo (the `date` tool gives the number).
pub fn desktop_instant(tag: &str) -> Option<Instant> {
    let out = std::process::Command::new("date")
        .arg("+%H:%M|%u")
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let (time, number) = text.trim().split_once('|')?;
    let index = number.parse::<usize>().ok()?.checked_sub(1)?;
    let names = DAYS.iter().find(|(known, _)| *known == tag)?.1;
    Some(Instant {
        time: time.to_owned(),
        day: (*names.get(index)?).to_owned(),
    })
}
