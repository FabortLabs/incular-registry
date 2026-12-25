use crate::ui::{badge::BadgeVariant, diceui::badge_overflow::BadgeOverflow};
use incular::prelude::*;

const LABELS: [&str; 8] = [
    "Rust",
    "Design",
    "Accessibility",
    "Graphics",
    "Fonts",
    "Layout",
    "Animation",
    "Testing",
];

/// How many there are depends on the width.
pub fn preview() -> Widget {
    let widths = [380.0, 280.0, 170.0];
    let rows = widths.map(|width| {
        SizedBox::new()
            .width(width)
            .child(BadgeOverflow::new(LABELS))
    });
    Column::new(rows)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(16.0)
        .into()
}

/// Two lines
pub fn two_lines() -> Widget {
    let badges = BadgeOverflow::new(LABELS)
        .variant(BadgeVariant::Outline)
        .lines(2);
    SizedBox::new().width(240.0).child(badges).into()
}
