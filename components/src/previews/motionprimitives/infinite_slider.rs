use crate::ui::{badge::Badge, motionprimitives::infinite_slider::InfiniteSlider};
use incular::prelude::*;

pub fn preview() -> Widget {
    slider().into()
}

/// The other way
pub fn reverse() -> Widget {
    slider().reverse().into()
}

/// Upwards
pub fn vertical() -> Widget {
    SizedBox::new()
        .height(140.0)
        .child(slider().vertical())
        .into()
}

fn slider() -> InfiniteSlider {
    let places = ["Bergen", "Porto", "Kobe", "Aarhus", "Busan", "Hobart"];
    InfiniteSlider::new(places.map(Badge::new)).gap(12.0)
}
