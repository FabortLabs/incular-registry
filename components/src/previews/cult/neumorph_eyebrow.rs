use crate::ui::cult::neumorph_eyebrow::{EyebrowTone, NeumorphEyebrow};
use incular::prelude::*;

pub fn preview() -> Widget {
    NeumorphEyebrow::new("New in this version").into()
}

/// Tones
pub fn tones() -> Widget {
    let tones = [
        ("Neutral", EyebrowTone::Neutral),
        ("Blue", EyebrowTone::Blue),
        ("Green", EyebrowTone::Green),
    ];
    Row::new(tones.map(|(name, tone)| NeumorphEyebrow::new(name).tone(tone)))
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
