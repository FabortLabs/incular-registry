use crate::ui::wigggle::agenda::Agenda;
use incular::prelude::*;

pub fn preview() -> Widget {
    Agenda::new("Thursday", 14)
        .plan("Stand-up", "9:00 – 9:15")
        .plan("Lunch with Ines", "12:30")
        .plan("Dentist", "16:45 – 17:15")
        .into()
}

/// A free day
pub fn free() -> Widget {
    Agenda::new("Sunday", 17).into()
}
