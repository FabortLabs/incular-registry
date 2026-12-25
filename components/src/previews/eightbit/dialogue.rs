use crate::ui::eightbit::dialogue::Dialogue;
use incular::prelude::*;

pub fn preview() -> Widget {
    Dialogue::new("Old Hermit", "It's dangerous to go alone! Take this.").into()
}

/// The player
///
/// On the other side.
pub fn player() -> Widget {
    Dialogue::new("You", "Thanks. What is it?")
        .player(true)
        .into()
}
