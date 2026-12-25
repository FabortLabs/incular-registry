use crate::ui::{astryx::time_input::TimeInput, label::Label, wigggle::time::Time};
use incular::prelude::*;

pub fn preview() -> Widget {
    let start = Signal::new(Time::new(9, 30, 0));
    let end = Signal::new(Time::new(17, 0, 0));
    let field = |label: &str, input: TimeInput| {
        SizedBox::new().width(140.0).child(
            Column::new([Widget::from(Label::new(label)), input.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(6.0),
        )
    };
    Row::new([
        field("Start", TimeInput::new("Start", start)),
        field("End", TimeInput::new("End", end).twelve_hours()),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
