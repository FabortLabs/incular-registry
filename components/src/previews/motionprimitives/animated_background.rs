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

/// Follows the pointer
pub fn follow() -> Widget {
    let tabs = AnimatedBackground::new("Section", Signal::new(0), ["Home", "Work", "About"])
        .follow_pointer(true);
    SizedBox::new().width(300.0).child(tabs).into()
}
