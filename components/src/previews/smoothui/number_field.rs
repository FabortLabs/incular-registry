use crate::ui::{slider::Scale, smoothui::number_field::NumberField};
use incular::prelude::*;

pub fn preview() -> Widget {
    let fields = [
        NumberField::new("Guests", Signal::new(2.0)).scale(Scale::new(1.0, 12.0, 1.0)),
        NumberField::new("Dose in grams", Signal::new(7.5)).scale(Scale::new(0.0, 20.0, 0.25)),
    ];
    SizedBox::new()
        .width(180.0)
        .child(
            Column::new(fields)
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0),
        )
        .into()
}
