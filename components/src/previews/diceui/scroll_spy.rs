use crate::ui::{
    diceui::scroll_spy::{ScrollSpy, SpySection},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let section = |title: &'static str, height: f32| {
        let content = Builder::new(move |context| {
            let theme = Theme::of(context);
            let text = "What this part of the page says stands here. Scroll on and the link \
                        beside it changes.";
            let parts = [
                Text::new(title).style(Theme::title(theme.foreground)),
                Text::new(text).style(Theme::text(theme.muted_foreground)),
            ];
            Column::new(parts)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0)
                .into()
        });
        SpySection::new(title, height, content)
    };
    let sections = [
        section("Introduction", 180.0),
        section("Set up", 220.0),
        section("First steps", 260.0),
        section("Questions", 160.0),
    ];
    SizedBox::new()
        .width(440.0)
        .height(260.0)
        .child(ScrollSpy::new(sections))
        .into()
}
