use crate::ui::{
    cult::guide_lines::GuideLines,
    theme::{Theme, hex},
};
use incular::prelude::*;

fn page() -> Widget {
    let text = Builder::new(|context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(28.0);
        Text::new("Down the page").style(style).into()
    });
    Center::new(text).into()
}

pub fn preview() -> Widget {
    GuideLines::new(page()).into()
}

/// Colour
pub fn color() -> Widget {
    let lines = GuideLines::new(page()).light(hex(0x0e_a5_e9)).columns(10);
    SizedBox::new().height(200.0).child(lines).into()
}
