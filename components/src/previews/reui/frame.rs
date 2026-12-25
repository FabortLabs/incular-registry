use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    reui::frame::{Frame, FrameLook},
    theme::Theme,
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

fn sample() -> Frame {
    Frame::new([
        text("Harbour, 14 boats"),
        text("Pier, 3 boats"),
        text("Boathouse, empty"),
    ])
    .title("Moorings")
    .description("Counted this morning")
}

fn show(frame: Frame) -> Widget {
    SizedBox::new().width(400.0).child(frame).into()
}

pub fn preview() -> Widget {
    let edit = Button::new("Edit")
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Small);
    show(sample().actions(edit).footer(text("Next count at six")))
}

/// Joined
pub fn joined() -> Widget {
    show(sample().joined(true).padding(12.0))
}

/// Inverse
pub fn inverse() -> Widget {
    show(sample().look(FrameLook::Inverse))
}

/// Ghost
pub fn ghost() -> Widget {
    show(sample().look(FrameLook::Ghost))
}
