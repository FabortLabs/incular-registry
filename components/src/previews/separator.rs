use crate::ui::{
    badge::{Badge, BadgeVariant},
    separator::Separator,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Widget::from(Badge::new("Above").variant(BadgeVariant::Secondary)),
        Separator::horizontal().into(),
        Badge::new("Below").variant(BadgeVariant::Secondary).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}

/// Vertical
///
/// As high as its parent, which has to say how high that is.
pub fn vertical() -> Widget {
    let row = Row::new([
        Widget::from(Badge::new("Left").variant(BadgeVariant::Secondary)),
        Separator::vertical().into(),
        Badge::new("Right").variant(BadgeVariant::Secondary).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0);
    SizedBox::new().height(24.0).child(row).into()
}
