use crate::ui::fluid::confirmation::{Confirmation, Verdict};
use incular::prelude::*;

pub fn preview() -> Widget {
    Confirmation::new("Run the build?", Signal::new(Verdict::Asked))
        .detail("cargo build --release, in this folder")
        .into()
}

/// Answered
pub fn answered() -> Widget {
    Confirmation::new("Send the invoice?", Signal::new(Verdict::Approved))
        .detail("To Ines Marsh, for €48")
        .words(["Send", "Not now", "Sent", "Not sent"])
        .into()
}
