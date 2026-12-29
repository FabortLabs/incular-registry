use crate::ui::{
    kokonutui::command_button::{CommandButton, CommandKey, CommandKeys},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (CommandKeys::new(), Signal::new("Nothing yet")),
        |(keys, last), context| {
            let button = |label: &str, key, says: &'static str| {
                let last = last.clone();
                CommandButton::new(label, key, keys, move || {
                    last.set(says);
                })
            };
            let buttons = Wrap::new([
                button("Search", CommandKey::new(Code::KeyK, "K"), "Searching"),
                button(
                    "New window",
                    CommandKey::new(Code::KeyN, "N").shift(),
                    "A new window",
                ),
                button("Send", CommandKey::new(Code::Enter, "↵"), "Sent"),
            ])
            .spacing(8.0)
            .run_spacing(8.0);
            let color = Theme::of(context).muted_foreground;
            let last = Text::new(last.get()).style(Theme::text(color));
            let all = Column::new([Widget::from(buttons), last.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0);
            keys.listen(Padding::new(EdgeInsets::all(8.0), all))
        },
    )
}
