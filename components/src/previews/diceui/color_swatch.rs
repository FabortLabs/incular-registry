use crate::ui::{diceui::color_swatch::ColorSwatch, theme::hex};
use incular::prelude::*;

fn row(swatches: impl IntoIterator<Item = ColorSwatch>) -> Widget {
    Row::new(swatches)
        .main_axis_size(MainAxisSize::Min)
        .spacing(10.0)
        .into()
}

pub fn preview() -> Widget {
    let colors = [
        ("Red", 0xef_44_44),
        ("Amber", 0xf5_9e_0b),
        ("Green", 0x22_c5_5e),
        ("Blue", 0x3b_82_f6),
        ("Violet", 0x8b_5c_f6),
    ];
    row(colors.map(|(name, color)| ColorSwatch::new(name, Some(hex(color)))))
}

/// See-through
pub fn see_through() -> Widget {
    let lights = [(255, "Whole"), (170, "Two thirds"), (85, "One third")];
    row(lights.map(|(light, name)| {
        ColorSwatch::new(
            format!("Blue, {name}"),
            Some(Color::rgba(59, 130, 246, light)),
        )
        .size(48.0)
    }))
}

/// No colour
pub fn none() -> Widget {
    ColorSwatch::new("No colour", None).size(48.0).into()
}

/// Sizes
pub fn sizes() -> Widget {
    let sizes = [20.0, 32.0, 48.0, 64.0];
    row(sizes.map(|size| ColorSwatch::new("Violet", Some(hex(0x8b_5c_f6))).size(size)))
}
