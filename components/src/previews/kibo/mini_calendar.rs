use crate::ui::{date::Date, kibo::mini_calendar::MiniCalendar, now::now};
use incular::prelude::*;

pub fn preview() -> Widget {
    let selected: Signal<Option<Date>> = Signal::new(None);
    now(move |now| MiniCalendar::new(selected.clone(), now.date()).into())
}

/// Three days
pub fn three() -> Widget {
    let selected: Signal<Option<Date>> = Signal::new(None);
    now(move |now| {
        MiniCalendar::new(selected.clone(), now.date())
            .days(3)
            .into()
    })
}
