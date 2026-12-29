use crate::ui::wigggle::deployment::{Deployment, Health};
use incular::prelude::*;

pub fn preview() -> Widget {
    Deployment::new(
        "harbour-site",
        Health::Running,
        "Faster covers",
        "main",
        || {},
    )
    .note("Firewall active")
    .into()
}

/// Building
pub fn building() -> Widget {
    Deployment::new(
        "harbour-site",
        Health::Building,
        "New tide table",
        "tides",
        || {},
    )
    .into()
}
