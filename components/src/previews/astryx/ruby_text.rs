use crate::ui::astryx::ruby_text::RubyText;
use incular::prelude::*;

pub fn preview() -> Widget {
    // The Welsh name of a place, with what each word means.
    let words = [
        ("Llyn", "lake"),
        ("y", "of the"),
        ("Fan", "peak"),
        ("Fach", "little"),
    ];
    RubyText::new(words).size(32.0).into()
}
