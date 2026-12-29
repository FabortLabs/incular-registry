use crate::ui::kokonutui::helpful_rating::HelpfulRating;
use incular::prelude::*;

pub fn preview() -> Widget {
    HelpfulRating::new("Was this page helpful?", |_| {}).into()
}
