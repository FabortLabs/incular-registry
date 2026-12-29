use crate::ui::{
    ncdai::card_gallery::{CardGallery, GalleryCard},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |current, _| {
            let cards = [
                ("Lighter than a book", 0x33_41_55),
                ("All day, and the night too", 0x7c_2d_12),
                ("A screen for the sun", 0x14_53_2d),
                ("Made to be repaired", 0x4c_1d_95),
            ];
            let cards = cards.map(|(title, color)| {
                let text = Text::new(title).style(Theme::title(Color::WHITE).font_size(26.0));
                let card = Container::new()
                    .color(hex(color))
                    .padding(EdgeInsets::all(28.0))
                    .alignment(Alignment::TOP_LEFT)
                    .child(text);
                GalleryCard::new(title, card)
            });
            CardGallery::new("What is new", current.clone(), cards)
                .height(260.0)
                .into()
        },
    )
}
