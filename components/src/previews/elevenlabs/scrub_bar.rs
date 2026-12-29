use crate::ui::elevenlabs::scrub_bar::ScrubBar;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(72.0),
        |position, _| {
            let bar = ScrubBar::new("Interview", position.clone(), Duration::from_secs(184));
            SizedBox::new().width(380.0).child(bar).into()
        },
    )
}
