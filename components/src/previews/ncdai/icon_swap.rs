use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    ncdai::icon_swap::IconSwap,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |done, _| {
            let (set, done) = (done.clone(), done.get());
            Button::icon("Done", move |color| {
                let glyph = if done { Glyph::Check } else { Glyph::Plus };
                IconSwap::new(usize::from(done), icon(glyph, 16.0, color)).into()
            })
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                set.set(!done);
            })
            .into()
        },
    )
}
