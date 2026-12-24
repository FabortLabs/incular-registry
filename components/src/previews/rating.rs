use crate::ui::rating::Rating;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Rating::new("Your rating", Signal::new(3)),
        Rating::new("Average rating", Signal::new(4)).read_only(true),
        Rating::new("Service", Signal::new(2)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
