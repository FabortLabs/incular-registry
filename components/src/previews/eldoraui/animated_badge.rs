use crate::ui::{eldoraui::animated_badge::AnimatedBadge, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    AnimatedBadge::new("Version 2 is here").into()
}

/// Colours
pub fn color() -> Widget {
    let badges = [
        ("Beta", 0x00f9_7316),
        ("Stable", 0x0022_c55e),
        ("New", 0x00ec_4899),
    ];
    Row::new(badges.map(|(text, color)| AnimatedBadge::new(text).color(hex(color))))
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
