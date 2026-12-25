use crate::ui::kokonutui::location_picker::{LocationPicker, Town};
use incular::prelude::*;

pub fn preview() -> Widget {
    let town = Town::new(
        [
            "Harbour Road",
            "Mill Lane",
            "High Street",
            "Orchard Way",
            "Station Road",
        ],
        [
            "First Avenue",
            "Tanner Street",
            "King Street",
            "Weaver Street",
            "Church Street",
            "Hill Road",
        ],
    );
    LocationPicker::new(town, |_| {}).into()
}
