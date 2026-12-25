use crate::ui::wigggle::score::{Score, Team};
use incular::prelude::*;

pub fn preview() -> Widget {
    let teams = [Team::new("River City", 2), Team::new("North End", 1)];
    Score::new("City cup", "78 min", teams).into()
}
