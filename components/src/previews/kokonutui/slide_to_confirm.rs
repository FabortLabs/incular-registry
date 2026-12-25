use crate::ui::kokonutui::slide_to_confirm::SlideToConfirm;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(320.0)
        .child(SlideToConfirm::new("Slide to pay", || {}).done("Paid"))
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    let slide = SlideToConfirm::new("Fill in the address", || {}).enabled(false);
    SizedBox::new().width(300.0).child(slide).into()
}
