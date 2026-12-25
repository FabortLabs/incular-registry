use crate::ui::{card::Card, fancy::stacking_cards::StackingCards};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = |title: &str, text: &str| Card::new().title(title).description(text);
    let cards = [
        card(
            "Collect",
            "Scroll down, and the next card slides over this one.",
        ),
        card("Sort", "The tops of the others stay in view."),
        card("Share", "This is the last one."),
    ];
    SizedBox::new()
        .width(340.0)
        .child(StackingCards::new(200.0, cards))
        .into()
}
