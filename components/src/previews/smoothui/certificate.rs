use crate::ui::smoothui::certificate::Certificate;
use incular::prelude::*;

pub fn preview() -> Widget {
    Certificate::new(
        "Certificate of completion",
        "Amara Osei",
        "Has finished the course in sailing by the stars",
    )
    .issued("Harbour School", "14 March 2026")
    .into()
}

/// Another colour
pub fn color() -> Widget {
    Certificate::new("First place", "Jun Watanabe", "City run, ten kilometres")
        .issued("Riverside Club", "2 May 2026")
        .color(Color::rgba(17, 94, 89, 255))
        .into()
}
