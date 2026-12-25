use crate::ui::{slider::Slider, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Slider::new("Volume", Signal::new(40.0))
        .say(|value| format!("{value}%"))
        .into()
}

/// Range
///
/// Two handles, for the lowest and the highest.
pub fn range() -> Widget {
    let price = Signal::new((20.0, 75.0));
    Slider::range("Lowest price", "Highest price", price).into()
}

/// Scale
///
/// The lowest and the highest value, and the steps between them.
pub fn scale() -> Widget {
    let stars = Signal::new(3.0);
    Column::new([
        Widget::from(Slider::new("Stars", stars.clone()).scale(1.0, 5.0, 1.0)),
        Builder::new(move |context| {
            Text::new(format!("{} of 5", stars.get()))
                .style(Theme::text(Theme::of(context).foreground))
                .into()
        })
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}

/// Disabled
pub fn disabled() -> Widget {
    Slider::new("Balance", Signal::new(50.0))
        .enabled(false)
        .into()
}
