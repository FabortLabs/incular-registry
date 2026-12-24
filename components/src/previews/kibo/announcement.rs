use crate::ui::kibo::announcement::Announcement;
use incular::prelude::*;

pub fn preview() -> Widget {
    Announcement::new("New", "Components now come in groups")
        .on_press(|| {})
        .into()
}
