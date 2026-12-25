use crate::ui::kokonutui::hold_button::HoldButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    HoldButton::new("Hold to archive", || {})
        .done("Archived")
        .into()
}

/// Destructive
pub fn destructive() -> Widget {
    HoldButton::new("Hold to delete", || {})
        .done("Deleted")
        .destructive()
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    HoldButton::new("Nothing to archive", || {})
        .enabled(false)
        .into()
}
