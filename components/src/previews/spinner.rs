use crate::ui::spinner::Spinner;
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        Spinner::new("Loading messages").size(16.0),
        Spinner::new("Loading files"),
        Spinner::new("Loading photos").size(32.0),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0)
    .into()
}
