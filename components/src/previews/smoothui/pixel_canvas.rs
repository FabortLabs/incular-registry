use crate::ui::smoothui::pixel_canvas::{PixelCanvas, Pixels};
use incular::prelude::*;

const HEART: [&str; 11] = [
    "............",
    "..00....00..",
    ".0110..0110.",
    "011110011110",
    "014111111110",
    "011111111110",
    ".0111111110.",
    "..01111110..",
    "...011110...",
    "....0110....",
    ".....00.....",
];

pub fn preview() -> Widget {
    let palette = [
        Color::rgba(136, 19, 55, 255),
        Color::rgba(239, 68, 68, 255),
        Color::rgba(245, 158, 11, 255),
        Color::rgba(34, 197, 94, 255),
        Color::rgba(253, 164, 175, 255),
        Color::rgba(59, 130, 246, 255),
    ];
    Widget::with_mounted_value(
        move || Signal::new(Pixels::from_rows(&HEART, &palette)),
        move |pixels, _| {
            PixelCanvas::new("A heart", pixels.clone())
                .palette(palette)
                .pixel_size(20.0)
                .into()
        },
    )
}

/// An empty picture
///
/// `Pixels::new` takes the number of columns and rows.
pub fn empty() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Pixels::new(24, 12)),
        |pixels, _| {
            PixelCanvas::new("A drawing", pixels.clone())
                .pixel_size(12.0)
                .into()
        },
    )
}
