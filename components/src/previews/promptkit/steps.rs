use crate::ui::promptkit::steps::Steps;
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(true);
    let steps = Steps::new(
        "Looking through your notes",
        open,
        [
            "Searched 214 notes for \"garden\"",
            "Read the 6 that mention the shed",
            "Writing the shopping list",
        ],
    )
    .busy(true);
    SizedBox::new().width(320.0).child(steps).into()
}
