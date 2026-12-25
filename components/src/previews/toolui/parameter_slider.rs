use crate::ui::toolui::parameter_slider::{Parameter, ParameterSlider};
use incular::prelude::*;

pub fn preview() -> Widget {
    let parameters = [
        Parameter::new("Bass", 3.0, -12.0, 12.0)
            .step(0.5)
            .unit(" dB"),
        Parameter::new("Treble", -2.0, -12.0, 12.0)
            .step(0.5)
            .unit(" dB"),
    ];
    let card = ParameterSlider::new("Equalizer", parameters, |_values| {});
    SizedBox::new().width(400.0).child(card).into()
}
