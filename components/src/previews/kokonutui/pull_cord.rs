use crate::ui::kokonutui::pull_cord::PullCord;
use incular::prelude::*;

pub fn preview() -> Widget {
    example(true)
}

/// Off
pub fn off() -> Widget {
    example(false)
}

fn example(on: bool) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(on),
        |on, _| PullCord::new("Desk lamp", on.clone()).into(),
    )
}
