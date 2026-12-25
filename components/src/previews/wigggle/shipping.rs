use crate::ui::wigggle::shipping::Shipping;
use incular::prelude::*;

pub fn preview() -> Widget {
    Shipping::new(32.0, 50.0, |amount| format!("€{amount:.0}"))
        .action("Keep shopping", || {})
        .into()
}

/// Reached
pub fn reached() -> Widget {
    Shipping::new(58.0, 50.0, |amount| format!("€{amount:.0}"))
        .action("Check out", || {})
        .into()
}
