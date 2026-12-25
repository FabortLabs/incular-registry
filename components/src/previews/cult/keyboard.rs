use crate::ui::{cult::keyboard::Keyboard, theme::Theme};
use incular::prelude::*;

/// Press it, and then type.
pub fn preview() -> Widget {
    let last = Signal::new(String::new());
    let show = last.clone();
    let keyboard = Keyboard::new("Keyboard").on_key(move |code| {
        last.set(code.to_string());
    });
    let shown = Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        let last = show.get();
        let text = if last.is_empty() {
            "Press a key".into()
        } else {
            last
        };
        Text::new(text).style(style).into()
    });
    Column::new([Widget::from(keyboard), shown.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
