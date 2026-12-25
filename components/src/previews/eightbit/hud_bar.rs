use crate::ui::eightbit::hud_bar::{HudBar, HudKind};
use incular::prelude::*;

pub fn preview() -> Widget {
    HudBar::new(HudKind::Health, 72.0, 100.0).into()
}

/// Mana
pub fn mana() -> Widget {
    HudBar::new(HudKind::Mana, 30.0, 80.0).into()
}

/// Experience
///
/// Without segments.
pub fn experience() -> Widget {
    HudBar::new(HudKind::Experience, 640.0, 1000.0)
        .segments(0)
        .into()
}

/// Almost gone
///
/// Below a share that you can set with `low`, it changes colour.
pub fn low() -> Widget {
    HudBar::new(HudKind::Health, 15.0, 100.0)
        .label("Dragon")
        .into()
}
