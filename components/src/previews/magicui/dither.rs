use crate::ui::{
    magicui::dither::{Dither, DitherPattern},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Dither::default().into()
}

/// Ripple
pub fn ripple() -> Widget {
    Dither::new(DitherPattern::Ripple).into()
}

/// Plasma
pub fn plasma() -> Widget {
    Dither::new(DitherPattern::Plasma)
        .dot(6.0)
        .color(hex(0xa8_55_f7))
        .into()
}

/// Swirl
pub fn swirl() -> Widget {
    Dither::new(DitherPattern::Swirl).dot(3.0).into()
}

/// Sweep
pub fn sweep() -> Widget {
    Dither::new(DitherPattern::Sweep).into()
}

/// Blobs
pub fn blobs() -> Widget {
    Dither::new(DitherPattern::Blobs)
        .color(hex(0x10_b9_81))
        .into()
}
