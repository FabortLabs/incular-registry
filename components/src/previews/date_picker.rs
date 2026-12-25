use crate::ui::{date::Date, date_picker::DatePicker, now::now};
use incular::prelude::*;

pub fn preview() -> Widget {
    let due = Signal::new(None);
    now(move |now| {
        let today = now.date();
        let picker = DatePicker::new("Due date", due.clone(), today)
            .calendar(|calendar| calendar.min(today));
        SizedBox::new().width(220.0).child(picker).into()
    })
}

/// Nothing picked
pub fn placeholder() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    let picker = DatePicker::new("Birthday", Signal::new(None), today).placeholder("Pick a day");
    SizedBox::new().width(220.0).child(picker).into()
}

/// Disabled
pub fn disabled() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    let picker = DatePicker::new("Issued", Signal::new(Some(today)), today).enabled(false);
    SizedBox::new().width(220.0).child(picker).into()
}
