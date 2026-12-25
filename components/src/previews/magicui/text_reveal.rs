use crate::ui::magicui::text_reveal::TextReveal;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextReveal::new(
        300.0,
        "Scroll here, and every word of this text will light up, one after the other.",
    )
    .into()
}
