use crate::ui::wigggle::streaks::Streaks;
use incular::prelude::*;

pub fn preview() -> Widget {
    Streaks::new("Streaks", [("Wake up early", 13), ("Go for a run", 6)]).into()
}
