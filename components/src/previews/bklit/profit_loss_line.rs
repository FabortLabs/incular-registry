use crate::ui::bklit::profit_loss_line::ProfitLossLine;
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = [
        ("Jan", 12.0),
        ("Feb", 8.0),
        ("Mar", -4.0),
        ("Apr", -11.0),
        ("May", -3.0),
        ("Jun", 6.0),
        ("Jul", 14.0),
        ("Aug", 9.0),
        ("Sep", -2.0),
        ("Oct", 5.0),
    ];
    ProfitLossLine::new("Result of each month", months).into()
}

/// Another level
///
/// The price that was paid, not 0.
pub fn level() -> Widget {
    let days = [
        ("Mon", 101.0),
        ("Tue", 104.0),
        ("Wed", 98.0),
        ("Thu", 96.0),
        ("Fri", 103.0),
    ];
    let line = ProfitLossLine::new("Share price", days).level(100.0);
    SizedBox::new().height(200.0).child(line).into()
}
