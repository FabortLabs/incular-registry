use crate::ui::eightbit::select::Select;
use incular::prelude::*;

pub fn preview() -> Widget {
    let classes = ["Knight", "Thief", "Wizard", "Cook"];
    Select::new("Class", Signal::new(Some(0)), classes)
        .placeholder("Pick a class")
        .into()
}
