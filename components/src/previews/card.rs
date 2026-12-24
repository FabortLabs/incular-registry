use crate::ui::{
    button::{Button, ButtonVariant},
    card::Card,
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Card::new()
        .title("Create project")
        .description("Deploy your new project in one click.")
        .child(Builder::new(|context| {
            Text::new("Projects hold your files, settings and collaborators.")
                .style(Theme::text(Theme::of(context).card_foreground))
                .into()
        }))
        .footer(
            Row::new([
                Button::new("Cancel").variant(ButtonVariant::Outline),
                Button::new("Create"),
            ])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween),
        )
        .into()
}
