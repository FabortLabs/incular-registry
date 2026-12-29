use crate::ui::assistantui::comparison_card::{Candidate, ComparisonCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let traits = ["Bicycles", "A cabin", "Runs in winter"];
    let options = [
        Candidate::new("Fast ferry", "40 min", [None, None, Some("All year")]),
        Candidate::new(
            "Night boat",
            "6 hours",
            [Some("Up to 20 bicycles"), Some("Two beds"), None],
        ),
    ];
    let reason = "You asked to bring two bicycles, and only the night boat takes them.";
    ComparisonCard::new(traits, options, 1, reason).into()
}
