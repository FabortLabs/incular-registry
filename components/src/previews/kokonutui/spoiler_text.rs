use crate::ui::{kokonutui::spoiler_text::SpoilerText, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |shown, context: &BuildContext<'_>| {
            let color = Theme::of(context).foreground;
            Column::new([
                Text::new("The one who took the spoons was")
                    .style(Theme::text(color))
                    .into(),
                Widget::from(
                    SpoilerText::new("the magpie from the first chapter", shown.clone())
                        .style(Theme::title(color)),
                ),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0)
            .into()
        },
    )
}
