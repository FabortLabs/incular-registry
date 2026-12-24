use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let presses = Signal::new(0_u32);
    let counter = Builder::new(move |_| {
        let presses = presses.clone();
        Button::new(format!("Pressed {} times", presses.get()))
            .on_press(move || presses.update(|count| *count += 1))
            .into()
    });
    Wrap::new([
        counter.into(),
        Button::new("Secondary")
            .variant(ButtonVariant::Secondary)
            .into(),
        Button::new("Outline")
            .variant(ButtonVariant::Outline)
            .into(),
        Button::new("Ghost").variant(ButtonVariant::Ghost).into(),
        Button::new("Delete")
            .variant(ButtonVariant::Destructive)
            .into(),
        Button::new("Link").variant(ButtonVariant::Link).into(),
        Button::new("Small").size(ButtonSize::Small).into(),
        Button::new("Large").size(ButtonSize::Large).into(),
        Button::new("Disabled").enabled(false).into(),
        Widget::from(
            Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
                .variant(ButtonVariant::Outline),
        ),
    ])
    .spacing(8.0)
    .run_spacing(8.0)
    .cross_axis_alignment(WrapCrossAlignment::Center)
    .into()
}
