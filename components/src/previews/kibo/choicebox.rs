use crate::ui::kibo::choicebox::{Card, Choicebox};
use incular::prelude::*;

pub fn preview() -> Widget {
    let plan = Signal::new(Some("team"));
    let boxes = Choicebox::new(
        "Plan",
        plan,
        [
            Card::new("solo", "Solo", "For your own projects"),
            Card::new("team", "Team", "Shared projects and roles"),
            Card::new("company", "Company", "Single sign-on and audit logs"),
        ],
    );
    SizedBox::new().width(360.0).child(boxes).into()
}
