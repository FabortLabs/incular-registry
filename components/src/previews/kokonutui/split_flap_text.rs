use crate::ui::{button::Button, kokonutui::split_flap_text::SplitFlapText};
use incular::prelude::*;

const STOPS: [&str; 3] = ["Lisbon 9:40", "Oslo 10:15", "Naples 11:05"];

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |at, _| {
            let next = at.clone();
            let stop = STOPS.get(at.get()).copied().unwrap_or_default();
            Column::new([
                Widget::from(SplitFlapText::new(stop).length(12)),
                Button::new("Next train")
                    .on_press(move || next.update(|at| *at = (*at + 1) % STOPS.len()))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
        },
    )
}
