use crate::ui::fancy::text_along_path::TextAlongPath;
use incular::prelude::*;
use std::time::Duration;

const AREA: Size = Size {
    width: 380.0,
    height: 140.0,
};

pub fn preview() -> Widget {
    TextAlongPath::new(
        "Up the hill and down again, and home before the rain",
        hill(),
        AREA,
    )
    .into()
}

/// Moving
pub fn moving() -> Widget {
    TextAlongPath::new("Over the hill we go", hill(), AREA)
        .size(22.0)
        .moving(Duration::from_secs(10))
        .into()
}

fn hill() -> Path {
    let mut path = Path::builder();
    path.move_to(Offset::new(0.0, 130.0));
    path.cubic_to(
        Offset::new(120.0, 130.0),
        Offset::new(100.0, 30.0),
        Offset::new(190.0, 30.0),
    );
    path.cubic_to(
        Offset::new(280.0, 30.0),
        Offset::new(260.0, 130.0),
        Offset::new(380.0, 130.0),
    );
    path.build()
}
