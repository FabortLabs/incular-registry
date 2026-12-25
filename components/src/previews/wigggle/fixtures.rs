use crate::ui::wigggle::fixtures::{Fixture, Fixtures};
use incular::prelude::*;

pub fn preview() -> Widget {
    Fixtures::new(
        "Next games",
        [
            Fixture::new("Harbour FC", "Old Mill", "Sat 6", "15:30"),
            Fixture::new("Northside", "Harbour FC", "Wed 10", "20:00"),
            Fixture::new("Harbour FC", "Railway", "Sun 14", "17:00"),
        ],
    )
    .into()
}
