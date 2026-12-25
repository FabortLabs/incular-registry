use crate::ui::smoothui::stretch_stepper::StretchStepper;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(24),
        |value, _| StretchStepper::new("Guests", value.clone(), 0..=500).into(),
    )
}

/// At its end
///
/// It cannot go below its lowest number.
pub fn end() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |value, _| StretchStepper::new("Copies", value.clone(), 1..=20).into(),
    )
}
