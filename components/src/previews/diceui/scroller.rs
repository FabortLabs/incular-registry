use crate::ui::{badge::Badge, diceui::scroller::Scroller, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let lines = Builder::new(|context| {
        let theme = Theme::of(context);
        let lines = (1..=20).map(|number| {
            Text::new(format!("Line {number} of a long list")).style(Theme::text(theme.foreground))
        });
        Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(10.0)
            .into()
    });
    SizedBox::new()
        .width(260.0)
        .height(220.0)
        .child(Scroller::new(lines))
        .into()
}

/// Sideways, with buttons
pub fn buttons() -> Widget {
    let tags = [
        "Architecture",
        "Books",
        "Cinema",
        "Dance",
        "Engineering",
        "Film",
        "Gardening",
        "History",
    ];
    let tags = Row::new(tags.map(Badge::new))
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
    SizedBox::new()
        .width(340.0)
        .height(48.0)
        .child(Scroller::new(Center::new(tags)).horizontal().buttons())
        .into()
}
