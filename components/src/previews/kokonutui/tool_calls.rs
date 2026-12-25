use crate::ui::kokonutui::tool_calls::{CallState, ToolCall, ToolCalls};
use incular::prelude::*;

pub fn preview() -> Widget {
    ToolCalls::new([
        ToolCall::new("Search", "\"harbour opening hours\"", "3 pages"),
        ToolCall::new(
            "Read",
            "harbour.example/visit",
            "Open from 9 to 17, closed on Mondays.",
        ),
        ToolCall::new("Calendar", "next Tuesday", "Free from 14 to 16."),
    ])
    .into()
}

/// While it runs
pub fn running() -> Widget {
    ToolCalls::new([
        ToolCall::new("Search", "\"ferry times\"", "5 pages"),
        ToolCall::new("Read", "ferry.example", "").state(CallState::Running),
    ])
    .into()
}

/// One failed
pub fn failed() -> Widget {
    ToolCalls::new([
        ToolCall::new("Search", "\"tides\"", "2 pages"),
        ToolCall::new("Read", "tides.example", "It took longer than 30 seconds.")
            .state(CallState::Failed),
    ])
    .into()
}
