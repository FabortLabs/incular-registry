use crate::ui::kokonutui::save_status::{SaveState, SaveStatus};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        SaveStatus::new(SaveState::Unsaved),
        SaveStatus::new(SaveState::Saving),
        SaveStatus::new(SaveState::Saved("just now".into())),
        SaveStatus::new(SaveState::Failed).on_retry(|| {}),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
