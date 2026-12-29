use crate::ui::assistantui::launcher::Launcher;
use incular::prelude::*;

pub fn preview() -> Widget {
    let prompts = [
        "When is high water?",
        "Find me a berth",
        "What is on today?",
    ];
    Launcher::new("Hello! What can I find for you?", prompts, |_| {})
        .unread(2)
        .into()
}
