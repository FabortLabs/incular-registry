use crate::ui::avatar::{Avatar, AvatarStack};
use incular::prelude::*;

pub fn preview() -> Widget {
    // `.image(Image::network(url))` or `Image::asset(path)` adds a picture.
    Avatar::new("Ada Lovelace").size(56.0).into()
}

/// Sizes
pub fn sizes() -> Widget {
    Row::new([
        Avatar::new("Grace Hopper").size(24.0),
        Avatar::new("Grace Hopper"),
        Avatar::new("Grace Hopper").size(56.0),
        Avatar::new("Grace Hopper").size(72.0),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}

/// Stack
///
/// People who belong together.
pub fn stack() -> Widget {
    let team = ["Ada Lovelace", "Grace Hopper", "Alan Turing"];
    AvatarStack::new(team.map(Avatar::new)).into()
}

/// Stack with a limit
///
/// Past `most`, the rest are a number.
pub fn limited_stack() -> Widget {
    let team = [
        "Ada Lovelace",
        "Grace Hopper",
        "Alan Turing",
        "Katherine Johnson",
        "Edsger Dijkstra",
        "Barbara Liskov",
    ];
    AvatarStack::new(team.map(Avatar::new))
        .most(3)
        .size(48.0)
        .into()
}
