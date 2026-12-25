use crate::ui::{button::Button, motionprimitives::text_morph::TextMorph};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |saved, _| {
            let (done, signal) = (saved.get(), saved.clone());
            let (text, label) = if done {
                ("Changes saved", "Undo")
            } else {
                ("Save changes", "Save")
            };
            Column::new([
                Widget::from(TextMorph::new(text)),
                Button::new(label)
                    .on_press(move || {
                        signal.set(!done);
                    })
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
        },
    )
}
