use crate::ui::kbd::Kbd;
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([Kbd::new(["Ctrl", "K"]), Kbd::new(["Esc"])])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
