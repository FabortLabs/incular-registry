use crate::ui::progress::Progress;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Progress::new("Uploading photos", 0.25),
        Progress::new("Uploading videos", 0.7),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
