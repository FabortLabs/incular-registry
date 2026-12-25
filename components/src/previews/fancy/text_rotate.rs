use crate::ui::fancy::text_rotate::TextRotate;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(300.0)
        .child(TextRotate::new(["Make it work", "Make it right", "Make it fast"]).stay(Duration::from_millis(2200)))
        .into()
}
