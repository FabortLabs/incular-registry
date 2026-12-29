use crate::ui::assistantui::read_aloud::ReadAloud;
use incular::prelude::*;

pub fn preview() -> Widget {
    let text = "High water is at twenty past two, so the ferry leaves a little \
                earlier today. Be at the pier by two, and bring something warm.";
    ReadAloud::new(text, Signal::new(4), Signal::new(false)).into()
}
