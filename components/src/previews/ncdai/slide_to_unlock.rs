use crate::ui::{ncdai::slide_to_unlock::SlideToUnlock, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0_u32),
        |times, context| {
            let more = times.clone();
            let slide = SlideToUnlock::new("Slide to unlock", move || {
                more.update(|times| *times += 1);
            });
            let color = Theme::of(context).muted_foreground;
            let count = Text::new(format!("Unlocked {} times", times.get()));
            Column::new([
                Widget::from(SizedBox::new().width(260.0).child(slide)),
                count.style(Theme::small(color)).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0)
            .into()
        },
    )
}
