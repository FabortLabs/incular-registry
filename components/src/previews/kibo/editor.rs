use crate::ui::kibo::editor::Editor;
use incular::prelude::*;

const TEXT: &str = "## A day at the harbour

Be at the pier **by two**, and bring:

- something warm
- the _old_ map

> High water is at 14:20.";

/// Try the buttons, or type `/` on a new line.
pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || TextEditingController::with_text(TEXT),
        |text, _| Editor::new("Notes", text.clone()).into(),
    )
}

/// Empty
pub fn empty() -> Widget {
    Widget::with_mounted_value(TextEditingController::new, |text, _| {
        Editor::new("Notes", text.clone()).lines(4, 10).into()
    })
}
