use crate::ui::{
    button::{Button, ButtonVariant},
    diceui::tour::{Tour, TourStep},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let tour = Tour::new(
        Signal::new(None),
        [
            TourStep::new("Write", "Start a new page here."),
            TourStep::new("Share", "Send a page to your team."),
            TourStep::new("Look around again", "This button shows the tour once more."),
        ],
    );
    let button = |label: &str| Button::new(label).variant(ButtonVariant::Outline);
    let start = tour.clone();
    let top = Row::new([
        tour.stop(0, button("New page")),
        tour.stop(1, button("Share")),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0);
    let begin = Button::new("Show me around").on_press(move || start.start());
    Column::new([Widget::from(top), tour.stop(2, begin)])
        .main_axis_size(MainAxisSize::Min)
        .spacing(48.0)
        .into()
}
