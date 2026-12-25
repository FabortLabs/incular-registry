use crate::ui::fancy::vertical_cut_reveal::{Start, VerticalCutReveal};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        VerticalCutReveal::new("Good morning"),
        VerticalCutReveal::new("From the middle")
            .start(Start::Center)
            .downwards(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
