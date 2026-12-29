use crate::ui::assistantui::agent_card::AgentCard;
use incular::prelude::*;

pub fn preview() -> Widget {
    AgentCard::new(
        "Harbour guide",
        "Tidewater Tools",
        "Knows the tides, the berths and the rules of forty harbours.",
        Signal::new(false),
    )
    .version("2.1")
    .skill("Plan a passage", "Finds when to leave, and where to wait.")
    .skill("Book a berth", "Asks before it pays for anything.")
    .fact("Model", "Large")
    .fact("Address", "guide.example.com")
    .into()
}
