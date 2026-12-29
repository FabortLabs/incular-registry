use crate::ui::wigggle::innings::{Batting, Innings};
use incular::prelude::*;

pub fn preview() -> Widget {
    let first = Batting::new("Harbour", 287, 3, "50");
    let second = Batting::new("Old Mill", 200, 6, "30");
    Innings::new("Second game", first, second, 120).into()
}
