use crate::ui::promptkit::thinking_bar::ThinkingBar;
use incular::prelude::*;

pub fn preview() -> Widget {
    let bar = ThinkingBar::new("Thinking it over")
        .on_press(|| {})
        .on_stop("Answer now", || {});
    SizedBox::new().width(360.0).child(bar).into()
}
