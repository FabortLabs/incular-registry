use crate::ui::kibo::ticker::Ticker;
use incular::prelude::*;

pub fn preview() -> Widget {
    Ticker::new("ACME", "$175.41", 2.13).into()
}

/// Falling
pub fn falling() -> Widget {
    Ticker::new("INIT", "€18.02", -5.8).into()
}
