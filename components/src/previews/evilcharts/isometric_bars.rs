use crate::ui::evilcharts::isometric_bars::IsometricBars;
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = [
        ("January", 28.0),
        ("February", 34.0),
        ("March", 22.0),
        ("April", 41.0),
        ("May", 47.0),
        ("June", 31.0),
        ("July", 38.0),
    ];
    IsometricBars::new("Income per month, in thousands", months).into()
}
