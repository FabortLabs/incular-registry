use crate::ui::{
    diceui::relative_time_card::RelativeTimeCard, kibo::relative_time::Zone, now::Now,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        // Three hours before the example is first shown.
        || std::cell::Cell::new(None),
        |start, context| {
            let now = Now::of(context).unix();
            let at = start.get().unwrap_or(now - 3 * 3600);
            start.set(Some(at));
            let zones = [
                Zone::new("UTC", 0),
                Zone::new("New York", -4 * 3600),
                Zone::new("Tokyo", 9 * 3600),
            ];
            RelativeTimeCard::new(at, zones).into()
        },
    )
}
