use crate::ui::motionprimitives::text_shimmer::TextShimmer;
use incular::prelude::*;

pub fn preview() -> Widget {
    TextShimmer::new("Reading your documents...").into()
}
