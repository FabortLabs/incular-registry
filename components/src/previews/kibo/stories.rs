use crate::ui::{
    kibo::stories::{Stories, Story},
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let people = [
        ("Ada", 0xf4_3f_5e, 0xf5_9e_0b),
        ("Grace", 0x06_b6_d4, 0x3b_82_f6),
        ("Alan", 0x22_c5_5e, 0x0f_76_6e),
        ("Radia", 0xa8_55_f7, 0xec_48_99),
        ("Edsger", 0x64_74_8b, 0x0f_17_2a),
    ];
    let stories = people.map(|(name, from, to)| {
        let picture = LinearGradient::new(
            Offset::ZERO,
            Offset::new(120.0, 180.0),
            GradientStops::even(&[hex(from), hex(to)]),
        );
        Story::new(name, Container::new().background(picture)).on_open(|| {})
    });
    Stories::new("Stories", stories).into()
}
