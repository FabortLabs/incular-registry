use crate::ui::cult::vote_tally::{Suggestion, VoteTally};
use incular::prelude::*;

pub fn preview() -> Widget {
    VoteTally::new(
        "What should we build next?",
        [
            Suggestion::new("Dark mode", "For late nights", 128, Signal::new(true)),
            Suggestion::new("Export to PDF", "With page numbers", 74, Signal::new(false)),
        ],
    )
    .into()
}
