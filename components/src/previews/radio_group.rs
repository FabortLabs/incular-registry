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
            Radio::new("spacious", "Spacious"),
        ],
    )
    .into()
}

/// Nothing chosen
pub fn empty() -> Widget {
    RadioGroup::new(
        "Do you agree?",
        Signal::new(None),
        [Radio::new(true, "Yes"), Radio::new(false, "No")],
    )
    .into()
}

/// Disabled
///
/// One choice that is not available. The arrow keys pass over it.
pub fn disabled() -> Widget {
    RadioGroup::new(
        "Delivery",
        Signal::new(Some("post")),
        [
            Radio::new("post", "By post"),
            Radio::new("courier", "By courier").enabled(false),
            Radio::new("pickup", "Pick it up"),
        ],
    )
    .into()
}
