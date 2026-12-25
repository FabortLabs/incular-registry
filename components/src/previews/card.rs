use crate::ui::{
    button::{Button, ButtonVariant},
    card::Card,
    input::Input,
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

/// Title and description
pub fn heading() -> Widget {
    Card::new()
        .title("Storage")
        .description("12 of 50 GB used.")
        .into()
}

/// Content only
pub fn content() -> Widget {
    Card::new()
        .child(Builder::new(|context| {
            Text::new("A card without a heading, for whatever goes in it.")
                .style(Theme::text(Theme::of(context).card_foreground))
                .into()
        }))
        .into()
}

/// Form
pub fn form() -> Widget {
    let email = TextEditingController::new();
    Card::new()
        .title("Get the newsletter")
        .description("Once a month, about what is new.")
        .child(Input::new("Email", email).placeholder("you@example.com"))
        .footer(Button::new("Subscribe"))
        .into()
}
