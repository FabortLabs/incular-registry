use crate::ui::{cult::direction_tabs::DirectionTabs, theme::Theme};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    let text = Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        Text::new(text).style(style).align(TextAlign::Center).into()
    });
    SizedBox::new().width(300.0).child(text).into()
}

/// Choose a tab at either side.
pub fn preview() -> Widget {
    DirectionTabs::new("Plans", Signal::new(1))
        .tab("Free", || text("Three projects, for you alone."))
        .tab("Team", || {
            text("As many projects as you like, for up to ten people who work on them together.")
        })
        .tab("Company", || {
            text("Everything, for everyone, with someone to call.")
        })
        .into()
}
