use crate::ui::{ncdai::swap_grid::SwapGrid, typography::Typography};
use incular::prelude::*;

pub fn preview() -> Widget {
    let topics = [
        "Maps", "Trains", "Letters", "Gardens", "Radio", "Tides", "Birds",
    ];
    SizedBox::new()
        .width(380.0)
        .child(SwapGrid::new(4, topics.map(Typography::lead)))
        .into()
}
