use crate::ui::smoothui::pendulum_badge::PendulumBadge;
use incular::prelude::*;

pub fn preview() -> Widget {
    PendulumBadge::new("Noor Haddad", "Speaker", "No. 0147").into()
}

/// Another colour
pub fn color() -> Widget {
    PendulumBadge::new("Sam Rivera", "Volunteer", "No. 0032")
        .color(Color::rgba(4, 120, 87, 255))
        .into()
}
