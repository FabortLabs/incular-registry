use crate::ui::assistantui::effort_picker::{Effort, EffortPicker};
use incular::prelude::*;

pub fn preview() -> Widget {
    let levels = [
        Effort::new("Low", 2_000),
        Effort::new("Medium", 8_000),
        Effort::new("High", 32_000),
    ];
    EffortPicker::new(levels, Signal::new(Some(1)), 5_120).into()
}
