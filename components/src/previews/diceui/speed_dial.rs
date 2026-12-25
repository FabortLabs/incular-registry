use crate::ui::{
    diceui::speed_dial::{SpeedAction, SpeedDial, SpeedSide},
    icons::lucide,
    vector::vector,
};
use incular::prelude::*;

fn actions() -> [SpeedAction; 3] {
    [
        SpeedAction::new("Send", |color| vector(lucide::SEND, 18.0, color), || {}),
        SpeedAction::new("Plan", |color| vector(lucide::CALENDAR, 18.0, color), || {}),
        SpeedAction::new(
            "Archive",
            |color| vector(lucide::ARCHIVE, 18.0, color),
            || {},
        ),
    ]
}

pub fn preview() -> Widget {
    SpeedDial::new("Actions", actions()).into()
}

/// With labels
pub fn labels() -> Widget {
    SpeedDial::new("Actions", actions()).labels().into()
}

/// To the right
pub fn right() -> Widget {
    SpeedDial::new("Actions", actions())
        .side(SpeedSide::Right)
        .into()
}
