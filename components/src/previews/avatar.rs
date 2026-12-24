use crate::ui::avatar::{Avatar, AvatarStack};
use incular::prelude::*;

pub fn preview() -> Widget {
    // `.image(Image::network(url))` or `Image::asset(path)` adds a picture.
    let team = [
        "Ada Lovelace",
        "Grace Hopper",
        "Alan Turing",
        "Katherine Johnson",
        "Edsger Dijkstra",
        "Barbara Liskov",
    ];
    Row::new([
        Widget::from(Avatar::new("Ada Lovelace").size(56.0)),
        AvatarStack::new(team.map(Avatar::new)).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0)
    .into()
}
