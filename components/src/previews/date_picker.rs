use crate::ui::{date::Date, date_picker::DatePicker};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your app knows the user's time zone, so it supplies today's date.
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    let due = Signal::new(Some(today.add_days(12)));
    let picker = DatePicker::new("Due date", due, today).calendar(|calendar| calendar.min(today));
    SizedBox::new().width(220.0).child(picker).into()
}
