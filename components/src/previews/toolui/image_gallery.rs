use crate::ui::toolui::image_gallery::{ImageGallery, Picture};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

fn sky(colors: [Color; 2]) -> Widget {
    LayoutBuilder::new(move |_, room| {
        let low = room.max_height();
        let stops = GradientStops::even(&colors);
        let sky = LinearGradient::new(Offset::ZERO, Offset::new(0.0, low), stops);
        Container::new().background(sky).into()
    })
    .into()
}

pub fn preview() -> Widget {
    let picture = |caption: &str, shape: f32, colors: [Color; 2]| {
        Picture::new(caption, shape, move || sky(colors)).source("skies.example")
    };
    let (night, violet) = (Color::rgba(30, 27, 75, 255), Color::rgba(124, 58, 237, 255));
    let (gold, rose) = (
        Color::rgba(251, 191, 36, 255),
        Color::rgba(244, 114, 182, 255),
    );
    let (sea, mint) = (
        Color::rgba(14, 116, 144, 255),
        Color::rgba(110, 231, 183, 255),
    );
    ImageGallery::new(
        "Skies",
        [
            picture("Before the sun", 1.4, [night, violet]),
            picture("First light", 0.9, [violet, rose]),
            picture("Morning", 1.2, [rose, gold]),
            picture("Over the bay", 0.85, [sea, mint]),
            picture("Haze", 1.6, [mint, gold]),
            picture("Last ferry", 0.95, [gold, night]),
        ],
    )
    .into()
}
