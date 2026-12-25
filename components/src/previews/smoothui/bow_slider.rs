use crate::ui::smoothui::bow_slider::BowSlider;
use incular::prelude::*;

pub fn preview() -> Widget {
    let slider = BowSlider::new("Distance", Signal::new(28.0));
    SizedBox::new().width(400.0).child(slider).into()
}
