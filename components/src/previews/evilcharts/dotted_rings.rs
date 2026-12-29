use crate::ui::evilcharts::dotted_rings::DottedRings;
use incular::prelude::*;

pub fn preview() -> Widget {
    let goals = [("Move", 0.82), ("Exercise", 0.64), ("Stand", 0.45)];
    DottedRings::new("Goals of today", goals)
        .center("82%", "of the way")
        .into()
}
