use crate::ui::magicui::circular_progress::CircularProgress;
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        CircularProgress::new("Disk space used", 0.68),
        CircularProgress::new("Memory used", 0.25).size(96.0),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(32.0)
    .into()
}
