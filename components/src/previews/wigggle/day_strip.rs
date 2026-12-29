use crate::ui::{date::Date, now::now, wigggle::day_strip::DayStrip};
use incular::prelude::*;

/// What there is to do, by the day of the month.
fn plans(day: Date) -> Vec<(String, String)> {
    let plan = |what: &str, when: &str| (what.to_owned(), when.to_owned());
    match day.day() % 4 {
        0 => vec![plan("Stand-up", "9:00"), plan("Lunch with Ines", "12:30")],
        1 => vec![
            plan("Swim", "7:00"),
            plan("Release", "14:00"),
            plan("Concert", "20:00"),
        ],
        2 => Vec::new(),
        _ => vec![plan("Dentist", "16:45")],
    }
}

pub fn preview() -> Widget {
    let chosen = Signal::new(0);
    now(move |now| DayStrip::new(now.date(), chosen.clone(), plans).into())
}
