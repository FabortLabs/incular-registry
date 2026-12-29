use crate::ui::assistantui::cost_meter::{CostMeter, Spent};
use incular::prelude::*;

pub fn preview() -> Widget {
    let lines = [
        Spent::new("Large", 48_200, 3_100, 0.31),
        Spent::new("Small", 122_400, 9_800, 0.12),
        Spent::new("Search", 6_400, 420, 0.04),
    ];
    CostMeter::new(lines, 2.86).into()
}
