use crate::ui::neobrutalism::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Button::new("Press me").into()
}

/// Neutral
pub fn neutral() -> Widget {
    Button::new("Neutral")
        .variant(ButtonVariant::Neutral)
        .into()
}

/// Reverse
///
/// Its shadow appears under the pointer instead of going away.
pub fn reverse() -> Widget {
    Button::new("Reverse")
        .variant(ButtonVariant::Reverse)
        .into()
}

/// Flat
///
/// Without a shadow.
pub fn flat() -> Widget {
    Button::new("Flat").variant(ButtonVariant::Flat).into()
}

/// Disabled
pub fn disabled() -> Widget {
    Button::new("Not yet").enabled(false).into()
}
