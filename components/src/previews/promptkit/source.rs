use crate::ui::promptkit::source::Source;
use incular::prelude::*;

pub fn preview() -> Widget {
    // Hand the address to the system's browser in the callback.
    let language = Source::new(
        "https://doc.rust-lang.org/reference/",
        "The Rust Reference",
        "The main reference for the language, by chapter.",
        |_address| {},
    );
    let style = Source::new(
        "https://www.example.com/style",
        "A guide to style",
        "How to write code others like to read.",
        |_address| {},
    )
    .label("2");
    Wrap::new([language, style]).spacing(6.0).into()
}
