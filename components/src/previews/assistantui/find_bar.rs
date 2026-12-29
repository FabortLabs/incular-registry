use crate::ui::assistantui::find_bar::FindBar;
use incular::prelude::*;

/// Type "tide" to see three hits.
pub fn preview() -> Widget {
    let turns = [
        "When does the tide turn?",
        "At 14:20. It is a spring tide.",
        "Is the path open?",
        "Only at low tide.",
    ];
    FindBar::new(turns, |_| {}).into()
}
