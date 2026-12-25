use crate::ui::{
    button::Button,
    cult::intro_disclosure::{IntroDisclosure, IntroStep},
    icons::lucide,
    theme::Theme,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let steps = [
        (
            "Folders",
            "Drag a page onto another to put it inside.",
            lucide::FOLDER,
        ),
        (
            "Reminders",
            "Write a date anywhere, and it finds you.",
            lucide::BELL,
        ),
        (
            "Locks",
            "Close a page that nobody should change.",
            lucide::LOCK,
        ),
    ];
    let steps = steps.map(|(title, text, icon)| {
        let picture = Builder::new(move |context| {
            let theme = Theme::of(context);
            Container::new()
                .color(theme.muted)
                .child(Center::new(vector(icon, 56.0, theme.primary)))
                .into()
        });
        IntroStep::new(title, text).picture(picture)
    });
    let open = Signal::new(false);
    let press = open.clone();
    let button = Button::new("What is new").on_press(move || {
        press.set(true);
    });
    let intro = IntroDisclosure::new("What is new", open, steps);
    Stack::new([Widget::from(button), intro.into()]).into()
}
