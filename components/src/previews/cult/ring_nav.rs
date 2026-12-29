use crate::ui::{
    cult::ring_nav::RingNav,
    marks::{Mark, mark},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let item = |look: Mark| move |color, size| mark(look, size, color);
    RingNav::new("Pages", Signal::new(1))
        .item("Search", item(Mark::Search))
        .item("Files", item(Mark::Paperclip))
        .item("Drafts", item(Mark::Pencil))
        .item("Settings", item(Mark::Settings))
        .into()
}
