use crate::ui::alert::{Alert, AlertVariant};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Alert::new("Update ready").description("Restart the app to finish installing it."),
        Alert::new("Could not save")
            .description("The disk is full. Free some space and try again.")
            .variant(AlertVariant::Destructive),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .spacing(12.0)
    .into()
}
