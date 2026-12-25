use crate::ui::{kibo::reel::Reel, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let scenes = [
        ("The sea in the morning", 0x0e_a5_e9, 0xfd_e6_8a),
        ("A forest at noon", 0x16_a3_4a, 0x14_53_2d),
        ("The city at night", 0x1e_1b_4b, 0xdb_27_77),
    ];
    let pages = scenes.map(|(words, from, to)| {
        let picture = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, 420.0),
            GradientStops::even(&[hex(from), hex(to)]),
        );
        (
            words.to_owned(),
            Container::new().background(picture).into(),
        )
    });
    let at = Signal::new(0);
    let again = at.clone();
    Reel::new("A day out", pages, at)
        .size(236.0, 420.0)
        .on_end(move || {
            again.set(0);
        })
        .into()
}
