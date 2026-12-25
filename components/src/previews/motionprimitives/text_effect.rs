use crate::ui::{
    letters::Split,
    motionprimitives::text_effect::{Effect, TextEffect},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    TextEffect::new("Letter by letter").into()
}

/// Slide
pub fn slide() -> Widget {
    TextEffect::new("Up they come").effect(Effect::Slide).into()
}

/// Scale
pub fn scale() -> Widget {
    TextEffect::new("Growing into place")
        .effect(Effect::Scale)
        .into()
}

/// By word
pub fn words() -> Widget {
    TextEffect::new("One word after the other")
        .split(Split::Words)
        .into()
}
