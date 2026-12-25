use crate::ui::{
    eightbit::{accordion::Accordion, pixel::words},
    theme::Theme,
};
use incular::prelude::*;

fn answer(text: &'static str) -> Widget {
    Builder::new(move |context| words(text, Theme::of(context).muted_foreground, 12.0).into())
        .into()
}

pub fn preview() -> Widget {
    Accordion::new(Signal::new(Some(0)))
        .section("How do I save?", || answer("Find a camp fire and rest."))
        .section("Where is the key?", || answer("Under the third barrel."))
        .into()
}
