use crate::ui::magicui::dia_text_reveal::DiaTextReveal;
use incular::prelude::*;

pub fn preview() -> Widget {
    DiaTextReveal::new(["Write in colour", "Think in colour", "Dream in colour"]).into()
}

/// Once
///
/// One text comes in when it is first shown, and stays.
pub fn once() -> Widget {
    DiaTextReveal::new(["Here to stay"]).into()
}
