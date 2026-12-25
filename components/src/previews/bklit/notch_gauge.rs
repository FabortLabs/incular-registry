use crate::ui::bklit::notch_gauge::NotchGauge;
use incular::prelude::*;

pub fn preview() -> Widget {
    NotchGauge::new("Storage used", 72.0, 100.0)
        .unit("%")
        .size(240.0)
        .into()
}

/// Small
///
/// Fewer notches suit a smaller gauge.
pub fn small() -> Widget {
    NotchGauge::new("Fuel", 18.0, 60.0)
        .unit(" l")
        .notches(24)
        .size(160.0)
        .into()
}
