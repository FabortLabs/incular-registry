use crate::ui::{
    bubble::{Bubble, BubbleSide, BubbleVariant, bubbles, reactions},
    icons::lucide,
    theme::hex,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    bubbles([
        Bubble::new("Is the new build out?").variant(BubbleVariant::Secondary),
        Bubble::new("It went out an hour ago. Two people have already found the hidden level.")
            .side(BubbleSide::End),
        Bubble::new("Only two?").variant(BubbleVariant::Secondary),
    ])
}

/// Secondary
pub fn secondary() -> Widget {
    Bubble::new("The usual look of what others say.")
        .variant(BubbleVariant::Secondary)
        .into()
}

/// Tinted
pub fn tinted() -> Widget {
    Bubble::new("The primary colour, but quiet.")
        .variant(BubbleVariant::Tinted)
        .into()
}

/// Outline
pub fn outline() -> Widget {
    Bubble::new("Only a line around it.")
        .variant(BubbleVariant::Outline)
        .into()
}

/// Ghost
///
/// No box, and all the width, for long answers.
pub fn ghost() -> Widget {
    Bubble::new(
        "There are two ways to do this. The first keeps the old files and adds \
         the new ones beside them, so nothing can break while you try it.",
    )
    .variant(BubbleVariant::Ghost)
    .into()
}

/// Destructive
///
/// For a message that did not arrive.
pub fn destructive() -> Widget {
    Bubble::new("Not sent. Check your connection.")
        .variant(BubbleVariant::Destructive)
        .side(BubbleSide::End)
        .into()
}

/// Reactions
pub fn with_reactions() -> Widget {
    let heart = vector(lucide::HEART, 14.0, hex(0xe1_1d_48));
    let star = vector(lucide::STAR, 14.0, hex(0xd9_77_06));
    Bubble::new("We are going to the lake on Saturday!")
        .variant(BubbleVariant::Secondary)
        .reactions(reactions(
            "A heart from Ada, a star from Alan",
            [heart, star],
        ))
        .into()
}

/// Suggested replies
///
/// Pressing one could send it.
pub fn suggestions() -> Widget {
    let replies = ["Sounds good", "What time?", "I cannot make it"];
    bubbles(replies.map(|reply| {
        Bubble::new(reply)
            .variant(BubbleVariant::Outline)
            .side(BubbleSide::End)
            .on_press(|| {})
    }))
}
