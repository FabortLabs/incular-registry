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

/// Headings
pub fn headings() -> Widget {
    Column::new([
        Typography::heading(1, "Heading 1"),
        Typography::heading(2, "Heading 2"),
        Typography::heading(3, "Heading 3"),
        Typography::heading(4, "Heading 4"),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}

/// Lead
pub fn lead() -> Widget {
    Typography::lead("What the page is about, a little larger.").into()
}

/// Paragraph
///
/// Backticks mark code.
pub fn paragraph() -> Widget {
    Typography::paragraph("Run `cargo test` before you push. It takes a minute.").into()
}

/// Quote
pub fn quote() -> Widget {
    Typography::quote("Make it work, make it right, make it fast.").into()
}

/// Muted
pub fn muted() -> Widget {
    Typography::muted("Last updated in May.").into()
}
