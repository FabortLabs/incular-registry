use crate::ui::{elapsed::elapsed, timer::every, wigggle::coupon::Coupon};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Coupon::new("20 %", "off your first order", "HARBOUR20").into()
}

/// While it lasts
pub fn ending() -> Widget {
    const SECOND: Duration = Duration::from_secs(1);
    let left = Signal::new(Duration::from_secs(7199));
    let shown = left.clone();
    let coupon = Builder::new(move |_| {
        Coupon::new("40 %", "Flash sale", "TIDE40")
            .ends(format!("{} left", elapsed(shown.get())))
            .into()
    });
    let tick = move || left.update(|left| *left = left.saturating_sub(SECOND));
    every(SECOND, Signal::new(true), tick, coupon)
}
