use crate::ui::ncdai::elastic_slider::ElasticSlider;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(40.0), Signal::new(1.5)),
        |(blur, scale), _| {
            let sliders = Column::new([
                ElasticSlider::new("Blur", blur.clone()).say(|value| format!("{value} px")),
                ElasticSlider::new("Scale", scale.clone())
                    .scale(0.5, 2.0, 0.1)
                    .say(|value| format!("{value}×")),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
            SizedBox::new().width(320.0).child(sliders).into()
        },
    )
}

/// Disabled
pub fn disabled() -> Widget {
    let slider = ElasticSlider::new("Contrast", Signal::new(60.0)).enabled(false);
    SizedBox::new().width(320.0).child(slider).into()
}
