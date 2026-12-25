use crate::ui::kibo::status::{ServiceStatus, Status};
use incular::prelude::*;

pub fn preview() -> Widget {
    Status::new(ServiceStatus::Online).into()
}

/// Degraded
pub fn degraded() -> Widget {
    Status::new(ServiceStatus::Degraded).into()
}

/// Maintenance
pub fn maintenance() -> Widget {
    Status::new(ServiceStatus::Maintenance).into()
}

/// Offline
pub fn offline() -> Widget {
    Status::new(ServiceStatus::Offline).into()
}

/// Your own words
pub fn label() -> Widget {
    Status::new(ServiceStatus::Offline).label("Down").into()
}
