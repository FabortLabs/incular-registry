use crate::ui::kokonutui::balloon_text::BalloonText;
use incular::prelude::*;

pub fn preview() -> Widget {
    BalloonText::new("HELLO").into()
}
