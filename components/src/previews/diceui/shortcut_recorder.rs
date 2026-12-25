use crate::ui::diceui::shortcut_recorder::ShortcutRecorder;
use incular::prelude::*;

/// Press the field and then the keys.
pub fn preview() -> Widget {
    let recorder = ShortcutRecorder::new("Open the search", Signal::new(None));
    SizedBox::new().width(260.0).child(recorder).into()
}

/// Any key
///
/// It takes a key alone too, as games do.
pub fn any_key() -> Widget {
    let recorder = ShortcutRecorder::new("Jump", Signal::new(None)).accept(|_| true);
    SizedBox::new().width(260.0).child(recorder).into()
}
