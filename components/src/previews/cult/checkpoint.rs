use crate::ui::{cult::checkpoint::Checkpoint, replay::Replay};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = || {
        let words = "Security checks, then the merge";
        Center::new(Checkpoint::new("Checking the packages", words))
    };
    let shown = Replay::new(card);
    SizedBox::new().height(280.0).child(shown).into()
}
