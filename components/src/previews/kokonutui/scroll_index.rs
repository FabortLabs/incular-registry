use crate::ui::{
    kokonutui::scroll_index::{IndexPart, ScrollIndex},
    theme::Theme,
};
use incular::prelude::*;

const PARTS: [(&str, &str); 6] = [
    (
        "Flour",
        "Strong flour holds the gas. Swap a fifth of it for rye if you like a darker crumb and a bread that keeps for longer.",
    ),
    (
        "Water",
        "Seventy parts to a hundred of flour. More of it makes larger holes, and a dough that is harder to shape.",
    ),
    (
        "Salt",
        "Two parts to a hundred. It slows the yeast down, so add it once the dough has rested for half an hour.",
    ),
    (
        "Time",
        "A night in the fridge does more for the taste than any kneading. The dough is ready when it has doubled.",
    ),
    (
        "Shape",
        "Pull the edges to the middle, turn it over, and drag it towards you until the skin is tight.",
    ),
    (
        "Heat",
        "As hot as the oven goes, with a lid for the first twenty minutes. Then take the lid off for the crust.",
    ),
];

pub fn preview() -> Widget {
    let parts = PARTS.map(|(title, text)| {
        let text = Builder::new(move |context| {
            let color = Theme::of(context).muted_foreground;
            Text::new(text).style(Theme::text(color)).into()
        });
        IndexPart::new(title, 110.0, text)
    });
    SizedBox::new()
        .width(400.0)
        .height(280.0)
        .child(ScrollIndex::new(parts))
        .into()
}
