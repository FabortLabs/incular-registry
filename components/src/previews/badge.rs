use crate::ui::badge::{Badge, BadgeVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        Badge::new("New"),
        Badge::new("Draft").variant(BadgeVariant::Secondary),
        Badge::new("Failed").variant(BadgeVariant::Destructive),
        Badge::new("v0.1.6").variant(BadgeVariant::Outline),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}
