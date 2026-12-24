use crate::ui::eightbit::badge::Badge;
use incular::prelude::*;

pub fn preview() -> Widget {
    let green = Color::rgba(21, 128, 61, 255);
    Row::new([
        Badge::new("LVL 42"),
        Badge::new("BOSS").colors(Color::rgba(185, 28, 28, 255), Color::WHITE),
        Badge::new("CO-OP").colors(green, Color::WHITE),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
