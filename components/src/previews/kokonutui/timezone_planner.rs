use crate::ui::kokonutui::timezone_planner::{Person, TimezonePlanner};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(15 * 60),
        |start, _| {
            let people = [
                Person::new("You", "Lisbon", 0),
                Person::new("Priya", "Mumbai", 330),
                Person::new("Diego", "Bogotá", -300),
            ];
            TimezonePlanner::new(people, start.clone()).into()
        },
    )
}
