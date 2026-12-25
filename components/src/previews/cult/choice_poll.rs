use crate::ui::cult::choice_poll::ChoicePoll;
use incular::prelude::*;

pub fn preview() -> Widget {
    let answers = [("Mountains", 48), ("Seaside", 61), ("City", 23)];
    let poll = |vote| ChoicePoll::new("Where to this summer?", Signal::new(vote), answers);
    Column::new([poll(None), poll(Some(0))])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(24.0)
        .into()
}
