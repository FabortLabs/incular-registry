use crate::ui::{
    calendar::DateRange,
    date::{Date, Weekday},
    kokonutui::stay_picker::StayPicker,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let day = |day| Date::new(2026, 6, day).unwrap_or(Date::MIN);
    Widget::with_mounted_value(
        move || {
            Signal::new(Some(DateRange {
                start: day(16),
                end: Some(day(20)),
            }))
        },
        move |stay, _| {
            let price = |night: Date| match night.weekday() {
                Weekday::Friday | Weekday::Saturday => 14_500,
                _ => 11_000,
            };
            let stay = StayPicker::new(day(12), stay.clone(), price, |_, _| {});
            SizedBox::new().width(330.0).child(stay).into()
        },
    )
}
