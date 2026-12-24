use crate::ui::kibo::pill::{Pill, PillTone};
use incular::prelude::*;

pub fn preview() -> Widget {
    Wrap::new([
        Pill::new("Deployed").tone(PillTone::Success),
        Pill::new("Building").pulsing(PillTone::Info),
        Pill::new("Failed").tone(PillTone::Error),
        Pill::new("Visitors").delta(12),
        Pill::new("Errors").delta(-8),
        Pill::new("rust").on_remove(|| {}),
    ])
    .spacing(8.0)
    .run_spacing(8.0)
    .into()
}
