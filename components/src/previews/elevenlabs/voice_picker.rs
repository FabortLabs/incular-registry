use crate::ui::elevenlabs::voice_picker::{Voice, VoicePicker};
use incular::prelude::*;

pub fn preview() -> Widget {
    VoicePicker::new(
        [
            Voice::new("Carys", "Welsh, warm, for stories"),
            Voice::new("Milo", "Young, quick, for games"),
            Voice::new("Odette", "Older, calm, for the news"),
            Voice::new("Sam", "Deep and slow"),
        ],
        Signal::new(Some(0)),
        Signal::new(None),
    )
    .into()
}
