use crate::ui::{eldoraui::holographic_card::HolographicCard, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = Container::new()
        .background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(220.0, 310.0),
            GradientStops::even(&[hex(0x0017_2554), hex(0x0058_1c87), hex(0x000f_172a)]),
        ))
        .child(SizedBox::expand());
    HolographicCard::new("Moonfish", "No. 14", picture).into()
}
