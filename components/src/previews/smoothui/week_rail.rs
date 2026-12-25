use crate::ui::smoothui::week_rail::{Week, WeekRail};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(2),
        |shown, _| {
            WeekRail::new(
                "Steps",
                [
                    Week::new("2 to 8 March", [0.4, 0.7, 1.0, 0.9, 0.3, 1.0, 0.6]),
                    Week::new("9 to 15 March", [1.0, 1.0, 0.8, 0.5, 0.95, 0.2, 0.7]),
                    Week::new("This week", [0.9, 1.0, 0.65, 1.0, 0.35, 0.0, 0.0]),
                ],
                shown.clone(),
            )
            .into()
        },
    )
}
