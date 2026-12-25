use crate::ui::wigggle::todo::Todo;
use incular::prelude::*;

pub fn preview() -> Widget {
    let task = |name, done| (name, Signal::new(done));
    Todo::new(
        "Today",
        [
            task("Water the plants", true),
            task("Call the bank", false),
            task("Buy bread", false),
        ],
    )
    .into()
}
