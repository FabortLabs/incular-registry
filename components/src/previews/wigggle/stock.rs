use crate::ui::wigggle::stock::Stock;
use incular::prelude::*;

pub fn preview() -> Widget {
    let course = [96.2, 97.8, 97.1, 99.4, 98.9, 101.3, 102.6, 101.9, 104.4];
    Stock::new("KITE", "Kite & Sons", course).into()
}

/// Going down
pub fn falling() -> Widget {
    let course = [58.4, 58.9, 57.2, 56.8, 57.5, 55.1, 54.6, 55.0, 53.7];
    Stock::new("ANVL", "Anvil Works", course).into()
}
