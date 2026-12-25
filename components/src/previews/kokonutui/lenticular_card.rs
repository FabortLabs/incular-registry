use crate::ui::{
    kokonutui::lenticular_card::LenticularCard,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = |name: &str, from: u32, to: u32| {
        Container::new()
            .background(LinearGradient::new(
                Offset::ZERO,
                Offset::new(220.0, 280.0),
                GradientStops::even(&[hex(from), hex(to)]),
            ))
            .alignment(Alignment::CENTER)
            .child(Text::new(name).style(Theme::title(Color::WHITE).font_size(34.0)))
    };
    LenticularCard::new(
        "Morning, noon and night",
        Size::new(220.0, 280.0),
        [
            picture("Morning", 0x00fb_7185, 0x00fd_ba74),
            picture("Noon", 0x0038_bdf8, 0x0022_c55e),
            picture("Night", 0x001e_1b4b, 0x007c_3aed),
        ],
    )
    .into()
}
