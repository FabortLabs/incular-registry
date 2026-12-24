use crate::ui::neobrutalism::badge::Badge;
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([Badge::new("New"), Badge::new("Draft").neutral()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
