use crate::ui::promptkit::system_message::{Notice, SystemMessage};
use incular::prelude::*;

pub fn preview() -> Widget {
    let messages = [
        SystemMessage::new(Notice::Info, "Ada can read this folder now."),
        SystemMessage::new(Notice::Warning, "This chat is almost full.")
            .action("New chat", || {}),
        SystemMessage::new(Notice::Error, "The answer did not come through.")
            .filled()
            .action("Try again", || {}),
    ];
    SizedBox::new()
        .width(400.0)
        .child(
            Column::new(messages)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0),
        )
        .into()
}
