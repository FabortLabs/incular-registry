use crate::ui::{
    magicui::{dotted_map::Place, globe::Globe},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let places = [
        Place::new("New York", 40.7, -74.0),
        Place::new("Lagos", 6.5, 3.4),
        Place::new("Berlin", 52.5, 13.4),
        Place::new("Mumbai", 19.1, 72.9),
        Place::new("Sydney", -33.9, 151.2),
    ];
    SizedBox::new()
        .width(340.0)
        .child(Globe::new(places).color(hex(0xfb_64_15)))
        .into()
}

/// From below
pub fn below() -> Widget {
    let globe = Globe::new([Place::new("Punta Arenas", -53.2, -70.9)]).tilt(-50.0);
    SizedBox::new().width(240.0).child(globe).into()
}
