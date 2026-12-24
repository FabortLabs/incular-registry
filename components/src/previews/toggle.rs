use crate::ui::{
    icon::{Glyph, icon},
    toggle::Toggle,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        Toggle::new("Bold", Signal::new(true)),
        Toggle::new("Italic", Signal::new(false)),
        Toggle::icon("Favourite", Signal::new(true), |color| {
            icon(Glyph::Star, 16.0, color)
        }),
        Toggle::new("Locked", Signal::new(false)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}
