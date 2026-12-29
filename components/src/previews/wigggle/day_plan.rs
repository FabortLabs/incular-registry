use crate::ui::wigggle::day_plan::{DayPlan, Entry};
use incular::prelude::*;

pub fn preview() -> Widget {
    let today = [
        Entry::new("Stand-up", "Room 2", "9:00", "9:15"),
        Entry::new("Lunch with Ines", "The Anchor", "12:30", "13:30"),
        Entry::new("Release", "Online", "16:00", "17:00"),
    ];
    let tomorrow = [Entry::new("Draw the new tiles", "Studio", "10:30", "12:30")];
    DayPlan::new()
        .day("Friday 12 June", today)
        .day("Tomorrow", tomorrow)
        .into()
}
