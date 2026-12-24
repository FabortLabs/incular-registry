use crate::ui::pagination::Pagination;
use incular::prelude::*;

pub fn preview() -> Widget {
    let page = Signal::new(5);
    Pagination::new("Search results pages", page, 12).into()
}
