use crate::ui::{slider::Scale, smoothui::scrub_value::ScrubValue};
use incular::prelude::*;

pub fn preview() -> Widget {
    let values = [
        ScrubValue::new("Width", Signal::new(64.0), Scale::new(0.0, 100.0, 1.0)).unit("px"),
        ScrubValue::new("Opacity", Signal::new(0.35), Scale::new(0.0, 1.0, 0.05)),
    ];
    SizedBox::new()
        .width(200.0)
        .child(
            Column::new(values)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0),
        )
        .into()
}
