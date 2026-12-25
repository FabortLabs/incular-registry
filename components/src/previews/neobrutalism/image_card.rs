use crate::ui::neobrutalism::image_card::ImageCard;
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let dusk = LinearGradient::new(
        Offset::ZERO,
        Offset::new(120.0, 180.0),
        GradientStops::even(&[
            Color::rgba(250, 204, 21, 255),
            Color::rgba(244, 63, 94, 255),
        ]),
    );
    let picture = Container::new().background(dusk);
    ImageCard::new(picture, "Dusk, seen from the roof", Size::new(240.0, 180.0)).into()
}
