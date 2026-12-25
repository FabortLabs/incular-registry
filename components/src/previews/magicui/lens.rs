use crate::ui::{
    magicui::{dotted_map::DottedMap, lens::Lens},
    theme::Theme,
};
use incular::prelude::*;

fn map() -> Widget {
    Builder::new(|context| {
        let map = Center::new(DottedMap::new([]));
        Container::new()
            .color(Theme::of(context).card)
            .child(map)
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    Lens::new(Size::new(420.0, 180.0), map)
        .zoom(2.5)
        .radius(56.0)
        .at(Offset::new(215.0, 70.0))
        .into()
}
