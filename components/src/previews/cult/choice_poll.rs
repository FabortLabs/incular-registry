use crate::ui::cult::choice_poll::ChoicePoll;
use incular::prelude::*;

pub fn preview() -> Widget {
    let answers = [("Mountains", 48), ("Seaside", 61), ("City", 23)];
    ChoicePoll::new("Where to this summer?", Signal::new(None), answers).into()
}

/// After the vote
///
/// Every answer shows its share.
pub fn voted() -> Widget {
    let answers = [("Mountains", 48), ("Seaside", 61), ("City", 23)];
    ChoicePoll::new("Where to this summer?", Signal::new(Some(0)), answers).into()
}
