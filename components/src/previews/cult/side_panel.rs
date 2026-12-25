use crate::ui::{button::Button, cult::side_panel::SidePanel, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    panel(true)
}

/// Closed
pub fn closed() -> Widget {
    panel(false)
}

fn panel(open: bool) -> Widget {
    let open = Signal::new(open);
    let close = open.clone();
    SidePanel::new("Invite people", open, move || {
        let close = close.clone();
        let text = Builder::new(|context| {
            let style = Theme::text(Theme::of(context).muted_foreground);
            let text = "They can read every page, and write once you let them.";
            Text::new(text).style(style).into()
        });
        let button = Button::new("Copy the link").on_press(move || {
            close.set(false);
        });
        Column::new([Widget::from(text), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    })
    .width(280.0)
    .into()
}
