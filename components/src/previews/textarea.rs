use crate::ui::textarea::Textarea;
use incular::prelude::*;

pub fn preview() -> Widget {
    let bio = TextEditingController::with_text("I paint, mostly landscapes.");
    Textarea::new("About you", bio).limit(160).into()
}
