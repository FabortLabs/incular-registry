use crate::ui::{fluid::file_thumbnail::FileThumbnail, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        FileThumbnail::new("Report.pdf"),
        FileThumbnail::new("Budget.xlsx"),
        // Your picture goes here.
        FileThumbnail::new("Lake.jpg").picture(Container::new().color(hex(0x4d_7c_a8))),
        FileThumbnail::new("README"),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
