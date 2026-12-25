use crate::ui::promptkit::system_message::{Notice, SystemMessage};
use incular::prelude::*;

pub fn preview() -> Widget {
    SystemMessage::new(Notice::Info, "Ada can read this folder now.").into()
}

/// Warning
pub fn warning() -> Widget {
    SystemMessage::new(Notice::Warning, "This chat is almost full.").into()
}

/// Error
pub fn error() -> Widget {
    SystemMessage::new(Notice::Error, "The answer did not come through.").into()
}

/// Filled
pub fn filled() -> Widget {
    SystemMessage::new(Notice::Info, "A new model is ready.")
        .filled()
        .into()
}

/// Action
pub fn action() -> Widget {
    SystemMessage::new(Notice::Error, "The answer did not come through.")
        .action("Try again", || {})
        .into()
}
