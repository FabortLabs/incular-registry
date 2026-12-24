use crate::ui::skeleton::Skeleton;
use incular::prelude::*;

pub fn preview() -> Widget {
    let lines = Column::new([
        Skeleton::new(16.0).width(200.0),
        Skeleton::new(16.0).width(140.0),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(8.0);
    Row::new([Widget::from(Skeleton::circle(48.0)), lines.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
