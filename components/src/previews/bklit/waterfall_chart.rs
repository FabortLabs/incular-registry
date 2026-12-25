use crate::ui::bklit::waterfall_chart::{Step, WaterfallChart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let steps = [
        ("Sales", Step::Change(420.0)),
        ("Services", Step::Change(180.0)),
        ("Income", Step::Total),
        ("Salaries", Step::Change(-290.0)),
        ("Rent", Step::Change(-85.0)),
        ("Profit", Step::Total),
    ];
    WaterfallChart::new("Where the profit comes from", steps).into()
}
