use crate::ui::kokonutui::bell_button::BellButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    example(false)
}

/// Following
pub fn following() -> Widget {
    example(true)
}

fn example(follows: bool) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(follows),
        |follows, _| {
            BellButton::new("Notify me", follows.clone())
                .count(128)
                .into()
        },
    )
}
