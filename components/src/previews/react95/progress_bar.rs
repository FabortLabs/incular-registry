use crate::ui::react95::{progress_bar::ProgressBar, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let bars = Column::new([
        ProgressBar::new("Copying", 0.45),
        ProgressBar::new("Installing", 0.7).tiles(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0);
    Window::new("Setup", bars).into()
}
