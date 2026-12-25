use crate::ui::pagination::Pagination;
use incular::prelude::*;

pub fn preview() -> Widget {
    let page = Signal::new(5);
    Pagination::new("Search results pages", page, 12).into()
}

/// Few pages
///
/// They all fit, so none are left out.
pub fn few() -> Widget {
    Pagination::new("Pages", Signal::new(0), 3).into()
}
