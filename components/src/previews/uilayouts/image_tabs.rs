use crate::ui::{
    theme::hex,
    uilayouts::image_tabs::{ImageTab, ImageTabs},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |color| Container::new().color(color);
    ImageTabs::new(
        Signal::new(0),
        [
            ImageTab::new(
                "Where are you?",
                "At the end of the pier, in the blue house.",
                picture(hex(0x4d_7c_a8)),
            ),
            ImageTab::new(
                "Is there a garden?",
                "Behind the house, and you may pick the pears.",
                picture(hex(0x4a_7a_55)),
            ),
            ImageTab::new(
                "Can I stay late?",
                "Until the last ferry leaves, at ten.",
                picture(hex(0x5b_4b_8a)),
            ),
        ],
    )
    .into()
}
