use crate::ui::assistantui::permission_grant::PermissionGrant;
use incular::prelude::*;

pub fn preview() -> Widget {
    let reach = [
        "Read the events of the next 30 days",
        "Add events, and change those it added",
    ];
    let answer = Signal::new(None);
    PermissionGrant::new("Use your calendar", "Planner", reach, answer, |_| {}).into()
}
