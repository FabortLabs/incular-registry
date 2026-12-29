use crate::ui::{
    ncdai::article_grid::{Article, ArticleGrid},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures and links go here.
    let article =
        |title, date, color| Article::new(title, date, Container::new().color(hex(color)), || {});
    ArticleGrid::new([
        article(
            "What a design system is for",
            "13 September 2026",
            0x64_74_8b,
        ),
        article("Colors that hold up at night", "21 April 2026", 0xc2_6d_4f),
        article(
            "We removed the spinner, and everything felt faster",
            "20 February 2026",
            0x4a_7a_6b,
        ),
        article(
            "A keyboard is not an edge case",
            "31 October 2025",
            0x7c_6a_a8,
        ),
    ])
    .into()
}
