use crate::ui::{kokonutui::halftone_background::HalftoneBackground, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    print(HalftoneBackground::new())
}

/// Colour and gap
pub fn color() -> Widget {
    print(HalftoneBackground::new().color(hex(0x00f4_3f5e)).gap(7.0))
}

fn print(print: HalftoneBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(print)
        .into()
}
