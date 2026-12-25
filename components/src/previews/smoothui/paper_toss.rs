use crate::ui::smoothui::paper_toss::PaperToss;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |gone, _| PaperToss::new("draft-3.txt", gone.clone()).into(),
    )
}
