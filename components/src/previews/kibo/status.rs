use crate::ui::kibo::status::{ServiceStatus, Status};
use incular::prelude::*;

pub fn preview() -> Widget {
    Wrap::new([
        Status::new(ServiceStatus::Online),
        Status::new(ServiceStatus::Degraded),
        Status::new(ServiceStatus::Maintenance),
        Status::new(ServiceStatus::Offline).label("Down"),
    ])
    .spacing(8.0)
    .run_spacing(8.0)
    .into()
}
