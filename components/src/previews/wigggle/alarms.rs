use crate::ui::wigggle::{alarms::Alarms, time::Time};
use incular::prelude::*;

pub fn preview() -> Widget {
    let alarm = |hour: i64, minute: i64, on| {
        (
            Time::from_seconds((hour * 60 + minute) * 60),
            Signal::new(on),
        )
    };
    Alarms::new(
        "Alarms",
        [alarm(7, 0, true), alarm(12, 30, false), alarm(22, 0, true)],
    )
    .into()
}
