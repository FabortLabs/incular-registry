use crate::ui::{
    now::now,
    wigggle::{digital_clock::DigitalClock, time::Time},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    now(|now| {
        let time = Time::from_seconds(now.local());
        DigitalClock::new(now.date().long(), time).into()
    })
}

/// Twelve hours
pub fn half_days() -> Widget {
    now(|now| {
        let time = Time::from_seconds(now.local());
        DigitalClock::new(now.date().long(), time)
            .half_days()
            .into()
    })
}
