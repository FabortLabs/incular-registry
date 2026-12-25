use crate::ui::kokonutui::slide_to_confirm::SlideToConfirm;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(320.0)
        .child(SlideToConfirm::new("Slide to pay", || {}).done("Paid"))
        .into()
}
