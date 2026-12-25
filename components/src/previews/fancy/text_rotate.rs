use crate::ui::{fancy::text_rotate::TextRotate, letters::Split};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(300.0)
        .child(
            TextRotate::new(["Make it work", "Make it right", "Make it fast"])
                .stay(Duration::from_millis(2200)),
        )
        .into()
}

/// By word
pub fn words() -> Widget {
    TextRotate::new(["Write it once", "Run it anywhere"])
        .split(Split::Words)
        .into()
}
