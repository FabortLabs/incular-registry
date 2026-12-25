use crate::ui::react95::window::Window;
use incular::prelude::*;

pub fn preview() -> Widget {
    Window::new("My computer", Text::new("2 drives, 1 printer"))
        .status("3 items")
        .on_close(|| {})
        .into()
}

/// Inactive
///
/// Behind another window, its title is grey.
pub fn inactive() -> Widget {
    Window::new("Recycle bin", Text::new("Empty"))
        .active(false)
        .on_close(|| {})
        .into()
}
