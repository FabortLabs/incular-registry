use crate::ui::{
    now::now,
    wigggle::{
        clock::{Clock, Dial},
        time::Time,
    },
};
use incular::prelude::*;

pub fn preview() -> Widget {
    now(|now| Clock::new("Time here", Time::from_seconds(now.local())).into())
}

/// Numbers
pub fn numbers() -> Widget {
    now(|now| {
        Clock::new("Time here", Time::from_seconds(now.local()))
            .dial(Dial::Numbers)
            .into()
    })
}

/// Roman numbers
pub fn roman() -> Widget {
    now(|now| {
        Clock::new("Time here", Time::from_seconds(now.local()))
            .dial(Dial::Roman)
            .into()
    })
}
