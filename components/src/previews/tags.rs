use crate::ui::tags::Tags;
use incular::prelude::*;

pub fn preview() -> Widget {
    let topics = Signal::new(["rust", "gui", "desktop"].map(String::from).to_vec());
    let draft = TextEditingController::new();
    Tags::new("Topics", topics)
        .field(draft, "Add a topic")
        .into()
}
