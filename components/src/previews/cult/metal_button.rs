use crate::ui::cult::metal_button::{Metal, MetalButton};
use incular::prelude::*;

pub fn preview() -> Widget {
    MetalButton::new("Steel", || {}).into()
}

/// Gold
pub fn gold() -> Widget {
    MetalButton::new("Gold", || {}).metal(Metal::Gold).into()
}

/// Bronze
pub fn bronze() -> Widget {
    MetalButton::new("Bronze", || {})
        .metal(Metal::Bronze)
        .into()
}
