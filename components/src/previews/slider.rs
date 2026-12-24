use crate::ui::slider::Slider;
use incular::prelude::*;

pub fn preview() -> Widget {
    let volume = Signal::new(40.0);
    let price = Signal::new((20.0, 75.0));
    Column::new([
        Slider::new("Volume", volume).say(|value| format!("{value}%")),
        Slider::range("Lowest price", "Highest price", price).scale(0.0, 100.0, 5.0),
        Slider::new("Balance", Signal::new(50.0)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
