use crate::ui::{
    letters::Split,
    motionprimitives::text_effect::{Effect, TextEffect},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        TextEffect::new("Letter by letter"),
        TextEffect::new("Up they come, word by word")
            .split(Split::Words)
            .effect(Effect::Slide),
        TextEffect::new("Growing into place").effect(Effect::Scale),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
