use crate::ui::assistantui::confidence_text::{Claim, Confidence, ConfidenceText};
use incular::prelude::*;

pub fn preview() -> Widget {
    ConfidenceText::new([
        Claim::new(
            "High water is at 14:20 today.",
            Confidence::Grounded,
            "the tide table of the harbour office",
        ),
        Claim::new(
            "The ferry should run on time.",
            Confidence::Inferred,
            "it was late only twice this month",
        ),
        Claim::new(
            "The pier will be quiet.",
            Confidence::Guessed,
            "nothing I found says so",
        ),
    ])
    .into()
}
