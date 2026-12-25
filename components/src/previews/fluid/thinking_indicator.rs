use crate::ui::fluid::thinking_indicator::ThinkingIndicator;
use incular::prelude::*;

pub fn preview() -> Widget {
    ThinkingIndicator::new(["Thinking", "Moonwalking", "Planning", "Refining"]).into()
}

/// Only words
pub fn plain() -> Widget {
    ThinkingIndicator::new(["Looking it up", "Reading", "Comparing"])
        .plain()
        .into()
}
