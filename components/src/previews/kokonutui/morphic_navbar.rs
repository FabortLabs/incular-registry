use crate::ui::kokonutui::morphic_navbar::MorphicNavbar;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |selected, _| {
            let links = ["Home", "Work", "Notes", "About"];
            MorphicNavbar::new("Main", links, selected.clone()).into()
        },
    )
}
