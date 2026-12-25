use crate::ui::{
    magicui::neon_card::NeonCard,
    theme::{Theme, hex},
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground);
        Text::new(text).style(style).into()
    })
    .into()
}

pub fn preview() -> Widget {
    NeonCard::new(text("Open all night")).padding(40.0).into()
}

/// Colours
pub fn colors() -> Widget {
    NeonCard::new(text("Fresh fruit"))
        .colors(hex(0xfa_cc_15), hex(0x22_c5_5e))
        .padding(40.0)
        .into()
}
