use crate::ui::{badge::Badge, card::Card, magicui::marquee::Marquee};
use incular::prelude::*;

pub fn preview() -> Widget {
    let review = |name: &str, text: &str| {
        let card = Card::new().title(name).description(text);
        SizedBox::new().width(220.0).child(card)
    };
    Marquee::new([
        review("Jack", "I've never seen anything like this before."),
        review("Jill", "I don't know what to say. I'm speechless."),
        review("John", "I'm at a loss for words. This is amazing."),
    ])
    .pause_on_hover(true)
    .into()
}

/// Reverse
pub fn reverse() -> Widget {
    let words = ["Fast", "Native", "Small", "Yours"];
    Marquee::new(words.map(Badge::new)).reverse(true).into()
}

/// Vertical
pub fn vertical() -> Widget {
    let words = ["Fast", "Native", "Small", "Yours", "Open"];
    let marquee = Marquee::new(words.map(Badge::new)).vertical();
    SizedBox::new()
        .width(120.0)
        .height(160.0)
        .child(marquee)
        .into()
}
