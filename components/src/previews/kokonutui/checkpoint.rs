use crate::ui::{kokonutui::checkpoint::Checkpoint, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |restored, context: &BuildContext<'_>| {
            let color = Theme::of(context).foreground;
            let after = if restored.get() {
                "Restored."
            } else {
                "The colours are changed in 12 files."
            };
            let restored = restored.clone();
            let line = Checkpoint::new("Before the new colours", "4 messages", move || {
                restored.set(true);
            });
            let text = |text| Text::new(text).style(Theme::text(color));
            let chat = Column::new([
                Widget::from(text("The build passes again.")),
                line.into(),
                text(after).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
            SizedBox::new().width(430.0).child(chat).into()
        },
    )
}
