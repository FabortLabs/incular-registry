use crate::ui::{
    fancy::box_carousel::{BoxCarousel, Turn},
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    example(Turn::Sideways)
}

/// Upwards
pub fn upwards() -> Widget {
    example(Turn::Upwards)
}

fn example(turn: Turn) -> Widget {
    let sides = [
        ("Dawn", 0x00fb_7185, 0x00fd_ba74),
        ("Noon", 0x0038_bdf8, 0x00a7_f3d0),
        ("Dusk", 0x0063_66f1, 0x00f4_72b6),
        ("Night", 0x000f_172a, 0x0033_4155),
    ];
    let sides = sides.map(|(name, from, to)| {
        let style = TextStyle::new()
            .font_size(28.0)
            .font_weight(FontWeight::W600)
            .color(Color::WHITE);
        let side = Container::new()
            .alignment(Alignment::CENTER)
            .background(LinearGradient::new(
                Offset::ZERO,
                Offset::new(220.0, 160.0),
                GradientStops::even(&[hex(from), hex(to)]),
            ))
            .child(Text::new(name).style(style));
        (name.to_owned(), side.into())
    });
    BoxCarousel::new("Times of day", Size::new(220.0, 160.0), sides)
        .turn(turn)
        .into()
}
