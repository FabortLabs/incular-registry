use crate::ui::radio_group::{Radio, RadioGroup};
use incular::prelude::*;

pub fn preview() -> Widget {
    let density = Signal::new(Some("comfortable"));
    RadioGroup::new(
        "Density",
        density,
        [
            Radio::new("compact", "Compact"),
            Radio::new("comfortable", "Comfortable"),
            Radio::new("spacious", "Spacious").enabled(false),
        ],
    )
    .into()
}
