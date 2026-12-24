use crate::ui::{badge::Badge, magicui::orbiting_circles::OrbitingCircles};
use incular::prelude::*;

pub fn preview() -> Widget {
    let orbit = |names: &[&str], radius: f32| {
        OrbitingCircles::new(names.iter().map(|name| Badge::new(*name)))
            .radius(radius)
            .child_size(64.0)
    };
    Stack::new([
        orbit(&["Text", "Layout", "Focus", "Input"], 150.0),
        orbit(&["Rust", "GPU"], 70.0).reverse(true),
    ])
    .alignment(Alignment::CENTER)
    .into()
}
