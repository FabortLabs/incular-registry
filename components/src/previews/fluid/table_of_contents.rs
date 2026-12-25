use crate::ui::fluid::table_of_contents::{Heading, TableOfContents};
use incular::prelude::*;

pub fn preview() -> Widget {
    let current = Signal::new(1);
    Builder::new(move |_| {
        let select = current.clone();
        let headings = [
            Heading::new("Getting started"),
            Heading::new("Theme"),
            Heading::new("Colors").level(1),
            Heading::new("Text").level(1),
            Heading::new("Components"),
        ];
        TableOfContents::new(headings, current.get(), move |index| {
            select.set(index);
        })
        .into()
    })
    .into()
}
