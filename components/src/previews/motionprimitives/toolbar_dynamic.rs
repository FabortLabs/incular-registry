use crate::ui::{
    button::{Button, ButtonVariant},
    icons::lucide,
    motionprimitives::toolbar_dynamic::ToolbarDynamic,
    theme::Theme,
    vector::vector,
};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(String::new()),
        |sought, context: &BuildContext<'_>| {
            let actions = [
                Button::icon("People", |color| vector(lucide::USERS, 16.0, color)),
                Button::icon("Files", |color| vector(lucide::FOLDER, 16.0, color)),
            ]
            .map(|button| button.variant(ButtonVariant::Ghost));
            let search = sought.clone();
            let bar = ToolbarDynamic::new("Project", actions, move |text| {
                search.set(text);
            });
            let said = match sought.get() {
                text if text.is_empty() => "Nothing to look for".to_owned(),
                text => format!("Looking for {text}"),
            };
            let said = Text::new(said).style(Theme::text(Theme::of(context).muted_foreground));
            Column::new([Widget::from(bar), said.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0)
                .into()
        },
    )
}
