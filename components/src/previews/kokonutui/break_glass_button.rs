use crate::ui::kokonutui::break_glass_button::BreakGlassButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    let button = BreakGlassButton::new(
        "Stop all deployments",
        "Everything that is on its way out is held back.",
        "Stop them",
        || {},
    );
    SizedBox::new().width(360.0).child(button).into()
}
