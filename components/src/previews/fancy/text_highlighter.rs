use crate::ui::fancy::text_highlighter::TextHighlighter;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        TextHighlighter::new("Marked from the start"),
        TextHighlighter::new("Marked under the pointer").on_hover(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(16.0)
    .into()
}
