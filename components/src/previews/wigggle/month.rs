use crate::ui::{date::Date, wigggle::month::Month};
use incular::prelude::*;

pub fn preview() -> Widget {
    let today = Date::new(2026, 6, 12).unwrap_or(Date::MIN);
    Row::new([
        Month::new(today),
        Month::new(today).counts((0..30).map(|day| day * 13 % 5)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
