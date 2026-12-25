use crate::ui::eightbit::leaderboard::{Leaderboard, Score};
use incular::prelude::*;

pub fn preview() -> Widget {
    Leaderboard::new(
        "High scores",
        [
            Score::new("grog", 31_950),
            Score::new("pixelpaula", 42_100),
            Score::new("you", 18_420).own(),
            Score::new("moth_lamp", 27_300),
            Score::new("oldtimer", 9_870),
        ],
    )
    .into()
}
