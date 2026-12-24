use crate::ui::elevenlabs::orb::Orb;
use incular::prelude::*;

pub fn preview() -> Widget {
    let level = Signal::new(0.4);
    SizedBox::new()
        .width(180.0)
        .height(180.0)
        .child(Orb::new("The assistant is speaking", level))
        .into()
}
