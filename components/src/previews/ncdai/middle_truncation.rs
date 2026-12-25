use crate::ui::ncdai::middle_truncation::MiddleTruncation;
use incular::prelude::*;

pub fn preview() -> Widget {
    let names = [
        "notes.txt",
        "annual-report-for-the-board-2025-final.pdf",
        "annual-report-for-the-board-2025-draft.pdf",
    ];
    let names = names.map(|name| MiddleTruncation::new(name).end(9));
    SizedBox::new()
        .width(220.0)
        .child(
            Column::new(names)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0),
        )
        .into()
}
