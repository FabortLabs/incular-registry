use crate::ui::alert::{Alert, AlertVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Alert::new("Update ready")
        .description("Restart the app to finish installing it.")
        .into()
}

/// Destructive
///
/// For what went wrong. Screen readers announce it right away.
pub fn destructive() -> Widget {
    Alert::new("Could not save")
        .description("The disk is full. Free some space and try again.")
        .variant(AlertVariant::Destructive)
        .into()
}

/// Title only
pub fn title_only() -> Widget {
    Alert::new("You are offline. Changes are kept on this computer.").into()
}
