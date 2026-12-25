use crate::ui::{button::Button, motionprimitives::sliding_number::SlidingNumber};
use incular::prelude::*;

pub fn preview() -> Widget {
    let price = Signal::new(128.4_f64);
    Builder::new(move |_| {
        let raise = price.clone();
        Column::new([
            Widget::from(SlidingNumber::new(price.get()).decimals(2).size(48.0)),
            Button::new("Raise by 7.35")
                .on_press(move || raise.update(|price| *price += 7.35))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
    })
    .into()
}
