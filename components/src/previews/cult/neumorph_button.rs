use crate::ui::cult::neumorph_button::{Intent, NeumorphButton};
use incular::prelude::*;

pub fn preview() -> Widget {
    NeumorphButton::new("Save").on_press(|| {}).into()
}

/// Primary
pub fn primary() -> Widget {
    NeumorphButton::new("Share")
        .intent(Intent::Primary)
        .on_press(|| {})
        .into()
}

/// Light
pub fn light() -> Widget {
    NeumorphButton::new("Cancel")
        .intent(Intent::Light)
        .on_press(|| {})
        .into()
}

/// Danger
pub fn danger() -> Widget {
    NeumorphButton::new("Delete")
        .intent(Intent::Danger)
        .on_press(|| {})
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    NeumorphButton::new("Not yet").enabled(false).into()
}
