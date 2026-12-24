use crate::ui::kibo::banner::Banner;
use incular::prelude::*;

pub fn preview() -> Widget {
    let visible = Signal::new(true);
    Banner::new(visible, "Version 2 is out.")
        .action("Read more", || {})
        .inset(true)
        .into()
}
