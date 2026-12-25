use crate::ui::{smoothui::time_machine::TimeMachine, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |front, context| {
            let theme = Theme::of(context);
            let window = |title: &str, words: &str| {
                let words = Column::new([
                    Text::new(title.to_owned()).style(Theme::title(theme.card_foreground)),
                    Text::new(words.to_owned()).style(Theme::text(theme.muted_foreground)),
                ])
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(6.0);
                Container::new()
                    .padding(EdgeInsets::all(18.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(theme.card)
                            .border(Border::new(1.0, theme.border))
                            .border_radius(BorderRadius::circular(12.0))
                            .box_shadow(Theme::elevation()),
                    )
                    .child(words)
            };
            TimeMachine::new(
                "Versions of the plan",
                Size::new(300.0, 130.0),
                [
                    (
                        "Today, 14:20",
                        window("The plan", "Four chapters and a map."),
                    ),
                    ("Today, 09:05", window("The plan", "Four chapters.")),
                    ("Yesterday", window("Plan", "Three chapters, no map.")),
                    ("Monday", window("Ideas", "A list of ten places.")),
                    ("1 March", window("Untitled", "")),
                ],
                front.clone(),
            )
            .into()
        },
    )
}
