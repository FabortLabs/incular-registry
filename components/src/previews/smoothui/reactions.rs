use crate::ui::smoothui::reactions::{Reaction, Reactions};
use incular::prelude::*;

pub fn preview() -> Widget {
    Reactions::new([
        Reaction::new("👍", "Thumbs up", 12, Signal::new(true)),
        Reaction::new("🎉", "Party", 4, Signal::new(false)),
        Reaction::new("👀", "Eyes", 1, Signal::new(false)),
    ])
    .into()
}
