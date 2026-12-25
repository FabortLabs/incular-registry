use crate::ui::eldoraui::testimonial_slider::{Testimonial, TestimonialSlider};
use incular::prelude::*;

pub fn preview() -> Widget {
    TestimonialSlider::new(
        "What readers say",
        [
            Testimonial::new(
                "I finished it on the night train and missed my stop.",
                "Ines Costa",
                "Proofreader",
            ),
            Testimonial::new(
                "My students now argue about commas.",
                "Tomas Berg",
                "Teacher",
            ),
            Testimonial::new(
                "The chapter on silence is very short.",
                "Mei Lin",
                "Sound engineer",
            ),
        ],
    )
    .into()
}
