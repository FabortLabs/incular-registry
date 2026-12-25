use crate::ui::{kokonutui::flow_field::FlowField, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    field(FlowField::new())
}

/// Colour and number
pub fn color() -> Widget {
    field(FlowField::new().color(hex(0x0006_b6d4)).lines(420))
}

fn field(field: FlowField) -> Widget {
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(field)
        .into()
}
