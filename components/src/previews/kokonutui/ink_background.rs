use crate::ui::kokonutui::ink_background::InkBackground;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(432.0)
        .height(280.0)
        .child(InkBackground::new(SizedBox::shrink()))
        .into()
}
