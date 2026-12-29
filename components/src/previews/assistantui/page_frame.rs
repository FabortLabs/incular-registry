use crate::ui::{assistantui::page_frame::PageFrame, countdown::countdown, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |loading, context| {
            let theme = Theme::of(context);
            let title = Text::new("Tide tables").style(Theme::title(theme.card_foreground));
            let start = loading.clone();
            let frame = PageFrame::new("tides.example.com", Center::new(title))
                .loading(loading.get())
                .on_reload(move || {
                    start.set(true);
                })
                .on_open(|| {});
            let frame = SizedBox::new().height(240.0).child(frame);
            if !loading.get() {
                return frame.into();
            }
            let own = loading.clone();
            let end = move || {
                own.set(false);
            };
            countdown(Duration::from_millis(1200), end, move |_| {
                frame.clone().into()
            })
        },
    )
}
