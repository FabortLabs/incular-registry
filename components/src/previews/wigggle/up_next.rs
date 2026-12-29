use crate::ui::{now::now, wigggle::up_next::UpNext};
use incular::prelude::*;

pub fn preview() -> Widget {
    now(|now| UpNext::new(now.date(), "Walk to the pier", "7:30").into())
}

/// With a call to join
pub fn call() -> Widget {
    now(|now| {
        UpNext::new(now.date(), "Stand-up", "in 7 minutes")
            .action("Join", || {})
            .into()
    })
}
