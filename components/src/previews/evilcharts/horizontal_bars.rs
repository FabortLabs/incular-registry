use crate::ui::evilcharts::{chart::Series, horizontal_bars::HorizontalBars, texture::Texture};
use incular::prelude::*;

const PLACES: [&str; 5] = ["Bergen", "Porto", "Kobe", "Aarhus", "Busan"];

pub fn preview() -> Widget {
    chart().into()
}

/// Stacked
pub fn stacked() -> Widget {
    chart().stacked().into()
}

/// Hatched
pub fn hatched() -> Widget {
    let ships = [Series::new("Ships", [41.0, 34.0, 28.0, 19.0, 12.0])];
    HorizontalBars::new("Ships per port", PLACES, ships)
        .texture(Texture::Hatched)
        .into()
}

fn chart() -> HorizontalBars {
    let ships = [
        Series::new("Arrived", [41.0, 34.0, 28.0, 19.0, 12.0]),
        Series::new("Left", [37.0, 36.0, 21.0, 14.0, 15.0]),
    ];
    HorizontalBars::new("Ships per port", PLACES, ships)
}
