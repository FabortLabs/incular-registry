use crate::ui::{eldoraui::hacker_background::HackerBackground, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    screen(HackerBackground::new())
}

/// Colour and size
pub fn color() -> Widget {
    screen(HackerBackground::new().color(hex(0x0038_bdf8)).size(20.0))
}

fn screen(rain: HackerBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(rain)
        .into()
}
