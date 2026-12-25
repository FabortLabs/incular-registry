use crate::ui::{
    button::{Button, ButtonVariant},
    kibo::dialog_stack::{DialogStack, DialogStackHandle, StackedDialog},
    theme::Theme,
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        Text::new(text).style(style).into()
    })
    .into()
}

fn buttons(handle: &DialogStackHandle, back: &str, next: &str) -> Vec<Widget> {
    let (lower, upper) = (handle.clone(), handle.clone());
    vec![
        Button::new(back)
            .variant(ButtonVariant::Outline)
            .on_press(move || lower.back())
            .into(),
        Button::new(next).on_press(move || upper.next()).into(),
    ]
}

pub fn preview() -> Widget {
    let (open, at) = (Signal::new(false), Signal::new(0));
    let start = (open.clone(), at.clone());
    let button = Button::new("Create a project").on_press(move || {
        start.1.set(0);
        start.0.set(true);
    });
    let dialogs = [
        StackedDialog::new(
            "Name it",
            |_| text("A short name is best. It can be changed later."),
            |handle| buttons(handle, "Cancel", "Next"),
        )
        .description("Step 1 of 3"),
        StackedDialog::new(
            "Invite people",
            |_| text("They get a message with a link."),
            |handle| buttons(handle, "Back", "Next"),
        )
        .description("Step 2 of 3"),
        StackedDialog::new(
            "All set",
            |_| text("The project is ready to be opened."),
            |handle| buttons(handle, "Back", "Done"),
        )
        .description("Step 3 of 3"),
    ];
    Stack::new([
        Widget::from(button),
        DialogStack::new(dialogs, open, at).into(),
    ])
    .into()
}
