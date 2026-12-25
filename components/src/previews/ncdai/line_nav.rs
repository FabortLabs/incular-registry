use crate::ui::ncdai::line_nav::LineNav;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |current, _| {
            let titles = ["Overview", "Install", "Usage", "Examples", "Questions"];
            let nav = LineNav::new("On this page", titles, current.clone());
            SizedBox::new().width(160.0).child(nav).into()
        },
    )
}
