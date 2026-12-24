use crate::ui::magicui::{dot_pattern::DotPattern, safari::Safari};
use incular::prelude::*;

pub fn preview() -> Widget {
    let page = SizedBox::new().height(180.0).child(DotPattern::new());
    Safari::new("example.com", page).into()
}
