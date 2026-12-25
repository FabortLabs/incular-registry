use crate::ui::kokonutui::undo_button::UndoButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    UndoButton::new("Archive", || {}).done("Archived").into()
}
