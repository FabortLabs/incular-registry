use crate::ui::{
    icon::{Glyph, icon},
    ncdai::link_grid::{Elsewhere, LinkGrid},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Logos and links of your own go here.
    let link = |title, glyph| Elsewhere::new(title, move |color| icon(glyph, 18.0, color), || {});
    LinkGrid::new([
        link("Source", Glyph::Folder),
        link("Videos", Glyph::Play),
        link("Writing", Glyph::File),
        link("Favorites", Glyph::Star),
        link("Talks", Glyph::Volume),
        link("Desktop", Glyph::Monitor),
    ])
    .into()
}
