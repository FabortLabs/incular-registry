use crate::ui::kokonutui::hold_button::HoldButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        HoldButton::new("Hold to archive", || {}).done("Archived"),
        HoldButton::new("Hold to delete", || {})
            .done("Deleted")
            .destructive(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
