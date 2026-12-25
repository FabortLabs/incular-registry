use crate::ui::kokonutui::tear_button::TearButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |torn, _| {
            TearButton::new("Delete workspace", torn.clone(), || {})
                .done("Workspace deleted")
                .into()
        },
    )
}
