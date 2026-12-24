use crate::ui::typography::Typography;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Typography::heading(1, "Getting started"),
        Typography::lead("Everything you need for your first window."),
        Typography::heading(3, "Run the app"),
        Typography::paragraph("Type `cargo run` in the project's folder."),
        Typography::quote("Make it work, make it right, make it fast."),
        Typography::muted("Last updated in May."),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
