use crate::ui::badge::{Badge, BadgeVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Badge::new("New").into()
}

/// Secondary
pub fn secondary() -> Widget {
    Badge::new("Draft").variant(BadgeVariant::Secondary).into()
}

/// Destructive
pub fn destructive() -> Widget {
    Badge::new("Failed")
        .variant(BadgeVariant::Destructive)
        .into()
}

/// Outline
pub fn outline() -> Widget {
    Badge::new("v0.1.6").variant(BadgeVariant::Outline).into()
}
