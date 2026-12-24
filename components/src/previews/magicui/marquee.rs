use crate::ui::{card::Card, magicui::marquee::Marquee};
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
