use crate::ui::{
    theme::hex,
    uilayouts::image_accordion::{ImageAccordion, Picture},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |color| Container::new().color(color);
    ImageAccordion::new(
        Signal::new(1),
        [
            Picture::new("Mountains", "Above the clouds", picture(hex(0x4d_7c_a8))),
            Picture::new(
                "Forest",
                "Early in the morning, after rain",
                picture(hex(0x4a_7a_55)),
            ),
            Picture::new("Desert", "Sand up to the sky", picture(hex(0xc2_8b_4e))),
            Picture::new("City", "Lights at night", picture(hex(0x5b_4b_8a))),
        ],
    )
    .into()
}
