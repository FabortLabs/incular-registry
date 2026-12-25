use crate::ui::smoothui::duration_picker::DurationPicker;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    DurationPicker::new("Timer", Signal::new(Duration::from_mins(25))).into()
}
