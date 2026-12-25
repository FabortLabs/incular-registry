use crate::ui::motionprimitives::animated_background::AnimatedBackground;
use incular::prelude::*;

pub fn preview() -> Widget {
    let view = Signal::new(1);
    SizedBox::new()
        .width(360.0)
        .child(AnimatedBackground::new(
            "Period",
            view,
            ["Day", "Week", "Month", "Year"],
        ))
        .into()
}
