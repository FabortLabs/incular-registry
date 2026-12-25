use crate::ui::{
    cult::loading_carousel::{LoadingCarousel, Tip},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |color| Container::new().color(color);
    let tips = [
        Tip::new(
            "Drag files onto the window to add them to a project.",
            picture(hex(0x3f_6f_b5)),
        ),
        Tip::new("Press / to search from anywhere.", picture(hex(0xb5_6a_3f))),
        Tip::new("Two people can edit at once.", picture(hex(0x3f_9a_6b))),
    ];
    SizedBox::new()
        .width(340.0)
        .child(LoadingCarousel::new(tips))
        .into()
}
