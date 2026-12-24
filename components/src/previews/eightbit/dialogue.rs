use crate::ui::eightbit::dialogue::Dialogue;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Dialogue::new("Old Hermit", "It's dangerous to go alone! Take this."),
        Dialogue::new("You", "Thanks. What is it?").player(true),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
