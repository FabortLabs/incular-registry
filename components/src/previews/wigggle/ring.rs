use crate::ui::wigggle::ring::Ring;
use incular::prelude::*;

pub fn preview() -> Widget {
    Ring::new("20 days left", 0.59, "€1,240", "left").into()
}
