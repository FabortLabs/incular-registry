use crate::ui::{
    countdown::pause,
    kokonutui::meeting_picker::{Booking, MeetingPicker, MeetingTime},
};
use incular::prelude::*;
use std::time::Duration;

fn times() -> [MeetingTime; 3] {
    [
        MeetingTime::new("Tue", "Nov", 11, (600, 630))
            .busy(
                [(510, 570), (780, 870)],
                [(540, 600), (660, 720), (900, 960)],
            )
            .note("Before their 11:00"),
        MeetingTime::new("Wed", "Nov", 12, (870, 900))
            .busy([(540, 660), (930, 1020)], [(600, 750), (780, 870)]),
        MeetingTime::new("Thu", "Nov", 13, (960, 990))
            .busy([(600, 720), (840, 960)], [(510, 570), (720, 930)])
            .note("End of day for both"),
    ]
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Booking::Open(None)),
        |booking, _| {
            let picker = MeetingPicker::new(
                "Roadmap sync",
                "Priya Shah",
                times(),
                booking.clone(),
                |_| {},
            )
            .about("30 min · CET");
            let mut layers: Vec<Widget> = vec![picker.into()];
            if booking.get() == Booking::Running {
                // The calendar of a real app, as time that goes by.
                let booking = booking.clone();
                let time = Duration::from_millis(900);
                let work = pause(time, SizedBox::shrink(), move || {
                    booking.set(Booking::Booked);
                });
                layers.push(Positioned::new(work).left(0.0).top(0.0).into());
            }
            SizedBox::new()
                .width(420.0)
                .child(Stack::new(layers))
                .into()
        },
    )
}
