use crate::ui::kokonutui::inline_edit::{EditPart, InlineEdit};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            Signal::new(vec![
                EditPart::same("We"),
                EditPart::change("are of the opinion", "think"),
                EditPart::same("that the ferry should run"),
                EditPart::change("", "twice"),
                EditPart::same("on Sundays"),
                EditPart::change("as well, too", "as well"),
                EditPart::same(", at least in summer."),
            ])
        },
        |parts, _| {
            SizedBox::new()
                .width(400.0)
                .child(InlineEdit::new(parts.clone()))
                .into()
        },
    )
}
