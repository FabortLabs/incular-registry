use crate::ui::{kokonutui::topo_background::TopoBackground, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    land(TopoBackground::new())
}

/// Colour and levels
pub fn color() -> Widget {
    land(TopoBackground::new().color(hex(0x0016_a34a)).levels(16))
}

fn land(land: TopoBackground) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(land)
        .into()
}
