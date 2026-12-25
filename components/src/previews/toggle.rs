use crate::ui::{
    icon::{Glyph, icon},
    toggle::Toggle,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Toggle::new("Bold", Signal::new(true)).into()
}

/// Icon
pub fn with_icon() -> Widget {
    Toggle::icon("Favourite", Signal::new(false), |color| {
        icon(Glyph::Star, 16.0, color)
    })
    .into()
}

/// Disabled
pub fn disabled() -> Widget {
    Toggle::new("Locked", Signal::new(false))
        .enabled(false)
        .into()
}
