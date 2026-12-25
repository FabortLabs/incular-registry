use crate::ui::smoothui::exposure_slider::ExposureSlider;
use incular::prelude::*;

pub fn preview() -> Widget {
    let slider = ExposureSlider::new("Exposure", Signal::new(18.0));
    SizedBox::new().width(360.0).child(slider).into()
}
