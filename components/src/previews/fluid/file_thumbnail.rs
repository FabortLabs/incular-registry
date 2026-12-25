use crate::ui::{fluid::file_thumbnail::FileThumbnail, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    FileThumbnail::new("Report.pdf").into()
}

/// Kinds
///
/// The colour and the text follow the end of the name.
pub fn kinds() -> Widget {
    Row::new(["Budget.xlsx", "main.rs", "Song.mp3", "README"].map(FileThumbnail::new))
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}

/// Picture
pub fn picture() -> Widget {
    // Your picture goes here.
    let picture = Container::new().color(hex(0x4d_7c_a8));
    FileThumbnail::new("Lake.jpg")
        .picture(picture)
        .size(96.0)
        .into()
}
