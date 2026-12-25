use crate::ui::{
    icons::lucide::{PENCIL, SHIP, WRENCH},
    smoothui::step_layers::{Layer, StepLayers},
    vector::{Vector, vector},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let sign = |sign: Vector, color| Center::new(vector(sign, 56.0, color));
    let layers = [
        Layer::new("Draw", sign(PENCIL, Color::rgba(37, 99, 235, 255))),
        Layer::new("Build", sign(WRENCH, Color::rgba(217, 119, 6, 255))),
        Layer::new("Ship", sign(SHIP, Color::rgba(5, 150, 105, 255))),
    ];
    StepLayers::new("Step", layers, Signal::new(0)).into()
}
