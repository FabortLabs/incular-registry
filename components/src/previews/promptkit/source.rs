use crate::ui::promptkit::source::Source;
use incular::prelude::*;

pub fn preview() -> Widget {
    // Hand the address to the system's browser in the callback.
    Source::new(
        "https://doc.rust-lang.org/reference/",
        "The Rust Reference",
        "The main reference for the language, by chapter.",
        |_address| {},
    )
    .into()
}

/// Numbered
///
/// With your own label in place of the site.
pub fn numbered() -> Widget {
    Source::new(
        "https://www.example.com/style",
        "A guide to style",
        "How to write code others like to read.",
        |_address| {},
    )
    .label("2")
    .into()
}
