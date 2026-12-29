use crate::ui::diceui::time_picker::{TimeOfDay, TimePicker};
use incular::prelude::*;

fn example(time: Option<TimeOfDay>, build: fn(Signal<Option<TimeOfDay>>) -> TimePicker) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(time),
        move |time, _| {
            let picker = build(time.clone());
            Align::new(Alignment::TOP_CENTER, picker)
                .height_factor(1.0)
                .into()
        },
    )
}

pub fn preview() -> Widget {
    example(TimeOfDay::new(14, 30, 0), |time| {
        TimePicker::new("Pickup time", time)
    })
}

/// Twelve hours
pub fn twelve_hours() -> Widget {
    example(TimeOfDay::new(9, 15, 0), |time| {
        TimePicker::new("Meeting time", time)
            .twelve_hours()
            .minute_step(15)
    })
}

/// With seconds
pub fn seconds() -> Widget {
    example(None, |time| TimePicker::new("Lap time", time).seconds())
}
