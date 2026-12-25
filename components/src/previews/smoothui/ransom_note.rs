use crate::ui::smoothui::ransom_note::RansomNote;
use incular::prelude::*;

pub fn preview() -> Widget {
    RansomNote::new("We have your cookies").into()
}

/// Another seed
///
/// The same words, cut out of other magazines.
pub fn seed() -> Widget {
    RansomNote::new("We have your cookies").seed(6).into()
}
