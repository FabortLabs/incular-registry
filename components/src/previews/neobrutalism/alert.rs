use crate::ui::neobrutalism::alert::Alert;
use incular::prelude::*;

pub fn preview() -> Widget {
    Alert::new("Heads up!", "You can add components to your app.").into()
}

/// Destructive
pub fn destructive() -> Widget {
    Alert::new("Something broke", "The upload stopped half way.")
        .destructive()
        .into()
}
