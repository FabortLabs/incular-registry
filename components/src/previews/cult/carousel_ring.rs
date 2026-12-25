use crate::ui::cult::carousel_ring::CarouselRing;
use crate::ui::theme::{Theme, hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

/// Drag the ring to turn it.
pub fn preview() -> Widget {
    let cards = [
        ("Coast", 0x02_84_c7, 0x22_d3_ee),
        ("Forest", 0x15_80_3d, 0x0084_cc16),
        ("Desert", 0xc2_41_0c, 0xfa_cc_15),
        ("Dusk", 0x6d_28_d9, 0xf4_72_b6),
        ("Snow", 0x47_55_69, 0xcb_d5_e1),
    ];
    let cards = cards.map(|(name, from, to)| {
        let light = LinearGradient::new(
            Offset::ZERO,
            Offset::new(140.0, 180.0),
            GradientStops::even(&[hex(from), hex(to)]),
        );
        let text = Text::new(name).style(Theme::title(Color::WHITE));
        let card = Container::new()
            .decoration(
                BoxDecoration::new()
                    .gradient(light)
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(Center::new(text));
        (name, card)
    });
    CarouselRing::new("Places", cards).into()
}
