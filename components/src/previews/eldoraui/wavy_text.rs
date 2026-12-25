use crate::ui::eldoraui::wavy_text::WavyText;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    WavyText::new("High tide").into()
}

/// Rough sea
pub fn rough() -> Widget {
    WavyText::new("Rough sea")
        .height(16.0)
        .period(Duration::from_secs(1))
        .into()
}
