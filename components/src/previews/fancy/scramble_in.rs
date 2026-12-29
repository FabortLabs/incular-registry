use crate::ui::{fancy::scramble_in::ScrambleIn, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    ScrambleIn::new("The signal is clear now").into()
}

/// Another jumble
pub fn symbols() -> Widget {
    Builder::new(|context| {
        ScrambleIn::new("Decoding the last message")
            .jumble("<>/\\|#%*+=")
            .ahead(8)
            .each(Duration::from_millis(70))
            .style(Theme::mono(Theme::text(Theme::of(context).foreground)))
            .into()
    })
    .into()
}
