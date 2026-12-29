use crate::ui::{
    date::Date,
    kibo::gantt::{Gantt, GanttItem, GanttRange},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    roadmap().into()
}

/// Days
pub fn days() -> Widget {
    roadmap().range(GanttRange::Days).into()
}

/// Quarters
pub fn quarters() -> Widget {
    roadmap().range(GanttRange::Quarters).into()
}

fn roadmap() -> Gantt {
    let day = |month, day| Date::new(2026, month, day).unwrap_or(Date::MIN);
    let (blue, orange, green) = (hex(0x25_7d_e0), hex(0xf0_72_1c), hex(0x10_a3_6b));
    let items = vec![
        GanttItem::new("App", "Offline maps", day(3, 2), day(3, 20), blue),
        GanttItem::new("App", "Share a route", day(3, 16), day(4, 10), orange),
        GanttItem::new("App", "Voice guide", day(4, 6), day(5, 8), blue),
        GanttItem::new("Server", "Faster search", day(3, 9), day(3, 27), green),
        GanttItem::new("Server", "Backups", day(3, 30), day(4, 17), orange),
    ];
    Gantt::new("Roadmap", Signal::new(items))
        .names(180.0)
        .markers([(day(3, 18), "Today")])
}
