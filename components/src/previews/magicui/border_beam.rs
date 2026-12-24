use crate::ui::{card::Card, magicui::border_beam::BorderBeam};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = Card::new()
        .title("Now playing")
        .description("The light goes around as long as the music does.");
    SizedBox::new()
        .width(320.0)
        .child(BorderBeam::new(card).length(200.0))
        .into()
}
