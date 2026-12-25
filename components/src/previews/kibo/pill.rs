use crate::ui::kibo::pill::{Pill, PillTone};
use incular::prelude::*;

pub fn preview() -> Widget {
    Pill::new("Deployed").tone(PillTone::Success).into()
}

/// Tones
pub fn tones() -> Widget {
    Wrap::new([
        Pill::new("Failed").tone(PillTone::Error),
        Pill::new("Slow").tone(PillTone::Warning),
        Pill::new("Planned").tone(PillTone::Info),
    ])
    .spacing(8.0)
    .run_spacing(8.0)
    .into()
}

/// Pulsing
///
/// For what is still going on.
pub fn pulsing() -> Widget {
    Pill::new("Building").pulsing(PillTone::Info).into()
}

/// Change
pub fn delta() -> Widget {
    Row::new([
        Pill::new("Visitors").delta(12),
        Pill::new("Errors").delta(-8),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}

/// Removable
pub fn removable() -> Widget {
    Pill::new("rust").on_remove(|| {}).into()
}
