use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    magicui::{
        bento_grid::{BentoCard, BentoGrid},
        dot_pattern::DotPattern,
        meteors::Meteors,
    },
};
use incular::prelude::*;

pub fn preview() -> Widget {
    BentoGrid::new([
        BentoCard::new("Saved", "Every change, as you type.").background(DotPattern::new()),
        BentoCard::new("Search", "Finds any file by its text.")
            .span(2)
            .background(Meteors::new())
            .action(
                Button::new("Try it")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Small),
            ),
        BentoCard::new("Shared", "One link for the whole team.").span(2),
        BentoCard::new("Private", "Encrypted at rest."),
    ])
    .row_height(180.0)
    .into()
}
