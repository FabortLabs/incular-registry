use crate::ui::{badge::Badge, fancy::marquee_along_path::MarqueeAlongPath};
use incular::prelude::*;

pub fn preview() -> Widget {
    let mut path = Path::builder();
    path.move_to(Offset::new(-60.0, 120.0)).cubic_to(
        Offset::new(140.0, -120.0),
        Offset::new(240.0, 340.0),
        Offset::new(480.0, 60.0),
    );
    let stops = ["Lisbon", "Madrid", "Lyon", "Turin", "Vienna", "Prague"];
    MarqueeAlongPath::new(
        Size::new(420.0, 220.0),
        &path.build(),
        stops.map(Badge::new),
    )
    .into()
}
