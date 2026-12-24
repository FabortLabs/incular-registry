use crate::ui::{badge::Badge, separator::Separator};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Widget::from(Badge::new("Above")),
        Separator::horizontal().into(),
        Container::new()
            .height(24.0)
            .child(
                Row::new([
                    Widget::from(Badge::new("Left")),
                    Separator::vertical().into(),
                    Badge::new("Right").into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0),
            )
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
