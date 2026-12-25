use crate::ui::{cult::expandable_screen::ExpandableScreen, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    ExpandableScreen::new("Book a call", Signal::new(false), || {
        Builder::new(|context| {
            let theme = Theme::of(context);
            Column::new([
                Text::new("Let us talk").style(Theme::title(theme.foreground).font_size(32.0)),
                Text::new("Half an hour, no slides. Tell us what you would like to build.")
                    .style(Theme::text(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
        })
        .into()
    })
    .into()
}
