use crate::ui::wigggle::visitors::Visitors;
use incular::prelude::*;

pub fn preview() -> Widget {
    Visitors::new("Visitors")
        .kind("Phone", 1578)
        .kind("Computer", 908)
        .kind("Tablet", 389)
        .kind("Other", 71)
        .into()
}
