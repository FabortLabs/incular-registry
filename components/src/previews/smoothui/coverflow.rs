use crate::ui::smoothui::coverflow::Coverflow;
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

fn cover(from: Color, to: Color) -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(150.0, 150.0),
        GradientStops::even(&[from, to]),
    );
    Container::new()
        .decoration(
            BoxDecoration::new()
                .gradient(light)
                .border_radius(BorderRadius::circular(8.0)),
        )
        .into()
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(2),
        |front, _| {
            Coverflow::new(
                "Albums",
                [
                    (
                        "Low Tide",
                        Color::rgba(14, 165, 233, 255),
                        Color::rgba(30, 58, 138, 255),
                    ),
                    (
                        "Paper Moon",
                        Color::rgba(250, 204, 21, 255),
                        Color::rgba(234, 88, 12, 255),
                    ),
                    (
                        "Night Bus",
                        Color::rgba(167, 139, 250, 255),
                        Color::rgba(76, 29, 149, 255),
                    ),
                    (
                        "Orchard",
                        Color::rgba(163, 230, 53, 255),
                        Color::rgba(21, 128, 61, 255),
                    ),
                    (
                        "Red Dust",
                        Color::rgba(251, 113, 133, 255),
                        Color::rgba(136, 19, 55, 255),
                    ),
                ]
                .map(|(name, from, to)| (name, cover(from, to))),
                front.clone(),
            )
            .into()
        },
    )
}
