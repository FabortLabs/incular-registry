use crate::ui::{magicui::shimmer_button::ShimmerButton, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    ShimmerButton::new("Get started").into()
}

/// Colours
pub fn colors() -> Widget {
    ShimmerButton::new("Go live")
        .colors(hex(0x1d_4e_d8), Color::WHITE)
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    ShimmerButton::new("Not yet").enabled(false).into()
}
