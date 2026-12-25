use crate::ui::{
    icon::{Glyph, icon},
    motionprimitives::dock::{Dock, DockItem},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let item = |label: &str, glyph| {
        DockItem::new(label, move |color, size| icon(glyph, size, color), || {})
    };
    Dock::new(
        "Apps",
        [
            item("Files", Glyph::Folder),
            item("Notes", Glyph::File),
            item("Music", Glyph::Volume),
            item("Films", Glyph::Play),
            item("Favourites", Glyph::Star),
        ],
    )
    .into()
}
