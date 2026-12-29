use crate::ui::evilcharts::score_arc::ScoreArc;
use incular::prelude::*;

pub fn preview() -> Widget {
    let bands = [
        (580.0, "Poor"),
        (670.0, "Fair"),
        (740.0, "Good"),
        (800.0, "Very good"),
        (850.0, "Excellent"),
    ];
    ScoreArc::new("Credit score", 762.0, bands)
        .low(300.0)
        .into()
}
