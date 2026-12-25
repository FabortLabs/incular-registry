use crate::ui::tags::Tags;
use incular::prelude::*;

pub fn preview() -> Widget {
    let topics = Signal::new(["rust", "gui", "desktop"].map(String::from).to_vec());
    let draft = TextEditingController::new();
    Tags::new("Topics", topics)
        .field(draft, "Add a topic")
        .into()
}

/// Without a field
///
/// Tags can be taken away and not added.
pub fn removable() -> Widget {
    let filters = Signal::new(["Unread", "From Ada"].map(String::from).to_vec());
    Tags::new("Filters", filters).into()
}
