use crate::ui::{badge::Badge, fancy::float::Float};
use incular::prelude::*;

pub fn preview() -> Widget {
    let words = ["Light", "as", "a", "feather"];
    let floating = words
        .into_iter()
        .zip([0.0, 0.3, 0.55, 0.8])
        .map(|(word, offset)| Float::new(Badge::new(word)).offset(offset));
    Row::new(floating)
        .main_axis_size(MainAxisSize::Min)
        .spacing(32.0)
        .into()
}
