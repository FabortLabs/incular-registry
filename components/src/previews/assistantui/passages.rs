use crate::ui::assistantui::passages::{Passage, Passages};
use incular::prelude::*;

pub fn preview() -> Widget {
    let found = [
        Passage::new(
            "harbour-rules.pdf",
            "page 4",
            0.92,
            "Boats longer than twelve metres call the harbour master before they enter.",
        ),
        Passage::new(
            "faq.md",
            "Mooring",
            0.61,
            "Guests may stay for three nights. Ask at the office if you need longer.",
        ),
    ];
    Passages::new("How do I enter the harbour?", found).into()
}
