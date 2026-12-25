use crate::ui::{
    date::Date,
    reui::event_calendar::{Event, EventCalendar},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let today = Date::new(2026, 6, 17).unwrap_or(Date::MIN);
    let day = |days| today.add_days(days);
    let (blue, green, orange) = (hex(0x25_63_eb), hex(0x16_a3_4a), hex(0xea_58_0c));
    let events = [
        Event::new("Conference", day(-9), blue).until(day(-6)),
        Event::new("Stand-up", day(0), green),
        Event::new("Design review", day(0), orange),
        Event::new("Lunch with Sam", day(0), blue),
        Event::new("Release", day(0), green),
        Event::new("Retrospective", day(2), orange),
        Event::new("Holiday", day(6), green).until(day(9)),
    ];
    let calendar = EventCalendar::new(Signal::new(today), today, events, |_event| {
        // Show the event here.
    });
    SizedBox::new().width(760.0).child(calendar).into()
}
