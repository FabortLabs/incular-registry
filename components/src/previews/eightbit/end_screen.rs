use crate::ui::eightbit::end_screen::{EndScreen, Outcome};
use incular::prelude::*;

pub fn preview() -> Widget {
    EndScreen::new(Outcome::Lost, || {})
        .stat("Score", "18 420")
        .stat("Best", "31 950")
        .on_leave(|| {})
        .into()
}

/// Won
pub fn won() -> Widget {
    EndScreen::new(Outcome::Won, || {})
        .stat("Time", "04:38")
        .stat("Coins", "96 of 100")
        .into()
}
