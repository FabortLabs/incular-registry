use crate::ui::{slider::Scale, smoothui::scrub_value::ScrubValue};
use incular::prelude::*;

pub fn preview() -> Widget {
    let width = ScrubValue::new("Width", Signal::new(64.0), Scale::new(0.0, 100.0, 1.0)).unit("px");
    SizedBox::new().width(200.0).child(width).into()
}

/// Small steps
pub fn decimals() -> Widget {
    let opacity = ScrubValue::new("Opacity", Signal::new(0.35), Scale::new(0.0, 1.0, 0.05));
    SizedBox::new().width(200.0).child(opacity).into()
}
