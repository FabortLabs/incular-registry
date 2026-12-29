use crate::ui::assistantui::schedule_card::ScheduleCard;
use incular::prelude::*;

pub fn preview() -> Widget {
    let on = Signal::new(true);
    ScheduleCard::new("Sum up the news", "Weekdays at 8:30", "Tomorrow, 8:30", on)
        .ran("Today, 8:30", true)
        .ran("Yesterday, 8:30", false)
        .ran("Wednesday, 8:30", true)
        .into()
}
