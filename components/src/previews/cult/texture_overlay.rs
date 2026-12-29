use crate::ui::{
    cult::texture_overlay::{OverlayTexture, TextureOverlay},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    use OverlayTexture as T;
    let textures = [
        ("Dots", T::Dots),
        ("Grid", T::Grid),
        ("Crosshatch", T::Crosshatch),
        ("Diagonal", T::Diagonal),
        ("Scattered", T::ScatteredDots),
        ("Halftone", T::Halftone),
        ("Triangles", T::Triangles),
        ("Chevrons", T::Chevrons),
        ("Paper", T::PaperGrain),
        ("Rows", T::HorizontalLines),
        ("Columns", T::VerticalLines),
    ];
    let tiles = textures.map(|(name, texture)| {
        let tile = Container::new()
            .width(100.0)
            .height(64.0)
            .color(hex(0xf6_c4_4d));
        let name = Builder::new(move |context| {
            let style = Theme::small(Theme::of(context).muted_foreground);
            Text::new(name).style(style).into()
        });
        Column::new([
            Widget::from(TextureOverlay::new(texture, tile)),
            name.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0)
    });
    Wrap::new(tiles).spacing(12.0).run_spacing(12.0).into()
}

/// Color
pub fn color() -> Widget {
    let card = Container::new()
        .height(120.0)
        .color(hex(0x1e_29_3b))
        .alignment(Alignment::CENTER)
        .child(Text::new("Night shift").style(Theme::title(Color::WHITE)));
    TextureOverlay::new(OverlayTexture::Halftone, card)
        .color(Color::rgba(255, 255, 255, 28))
        .into()
}
