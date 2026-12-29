use crate::ui::wigggle::box_score::BoxScore;
use incular::prelude::*;

pub fn preview() -> Widget {
    BoxScore::new(("HAR", [27, 34, 33, 26]), ("OLD", [31, 39, 24, 23])).into()
}
