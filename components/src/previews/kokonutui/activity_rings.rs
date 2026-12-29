use crate::ui::{
    kokonutui::activity_rings::{Activity, ActivityRings},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    today().into()
}

/// Without the numbers
pub fn bare() -> Widget {
    today().size(96.0).bare().into()
}

fn today() -> ActivityRings {
    let activities = [
        Activity::new(
            "Move",
            479.0,
            800.0,
            "kcal",
            [hex(0x00ff_2d55), hex(0x00ff_6b8b)],
        ),
        Activity::new(
            "Exercise",
            42.0,
            30.0,
            "min",
            [hex(0x0084_cc16), hex(0x00be_f264)],
        ),
        Activity::new(
            "Stand",
            9.0,
            12.0,
            "h",
            [hex(0x0006_b6d4), hex(0x0067_e8f9)],
        ),
    ];
    ActivityRings::new("Activity today", activities)
}
