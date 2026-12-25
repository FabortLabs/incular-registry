use crate::ui::{
    magicui::highlighter::{Highlighter, Stroke},
    theme::{Theme, hex},
};
use incular::prelude::*;

fn word(kind: Stroke, color: Color, word: &'static str) -> Widget {
    let word = Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(24.0);
        Text::new(word).style(style).into()
    });
    Highlighter::new(kind, word).color(color).into()
}

/// Every kind of mark.
pub fn preview() -> Widget {
    Wrap::new([
        word(Stroke::Circle, hex(0xef_44_44), "around"),
        word(Stroke::Underline, hex(0x3b_82_f6), "underlined"),
        word(Stroke::Box, hex(0x22_c5_5e), "boxed"),
        word(Stroke::StrikeThrough, hex(0xf9_73_15), "struck"),
        word(Stroke::CrossedOff, hex(0xa8_55_f7), "crossed off"),
        word(Stroke::Bracket, hex(0x06_b6_d4), "set apart"),
    ])
    .spacing(36.0)
    .run_spacing(36.0)
    .alignment(WrapAlignment::Center)
    .into()
}

/// Highlighted
///
/// With a broad pen, behind the words.
pub fn highlight() -> Widget {
    let words =
        Text::new("What matters most").style(TextStyle::new().font_size(24.0).color(Color::BLACK));
    Highlighter::new(Stroke::Highlight, words)
        .color(hex(0xfd_e0_47))
        .into()
}
