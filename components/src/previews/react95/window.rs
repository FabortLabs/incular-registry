use crate::ui::react95::window::Window;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Window::new("My computer", Text::new("2 drives, 1 printer"))
            .status("3 items")
            .on_close(|| {}),
        Window::new("Recycle bin", Text::new("Empty"))
            .active(false)
            .on_close(|| {}),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
