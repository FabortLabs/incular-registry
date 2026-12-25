use crate::ui::neobrutalism::select::Select;
use incular::prelude::*;

pub fn preview() -> Widget {
    let fruit = ["Apple", "Pear", "Quince", "Plum"];
    Select::new("Fruit", Signal::new(Some(1)), fruit)
        .placeholder("Pick a fruit")
        .into()
}
