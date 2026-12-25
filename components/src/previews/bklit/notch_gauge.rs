use crate::ui::bklit::notch_gauge::NotchGauge;
use incular::prelude::*;

pub fn preview() -> Widget {
    NotchGauge::new("Storage used", 72.0, 100.0)
        .unit("%")
        .size(240.0)
        .into()
}
