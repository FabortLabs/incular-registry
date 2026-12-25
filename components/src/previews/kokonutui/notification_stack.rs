use crate::ui::{
    icons::lucide,
    kokonutui::notification_stack::{Notification, NotificationStack},
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let all = [
                (
                    "Parcel at the door",
                    "Left with the neighbour",
                    "now",
                    lucide::SHOPPING_CART,
                ),
                (
                    "Rehearsal moved",
                    "Thursday at seven",
                    "9 min",
                    lucide::CALENDAR,
                ),
                (
                    "Three new readers",
                    "They like the maps",
                    "1 h",
                    lucide::USERS,
                ),
                ("Backup done", "Nothing to do", "3 h", lucide::ARCHIVE),
            ];
            let all = (0..).zip(all).map(|(id, (title, text, time, icon))| {
                Notification::new(id, title, text, time, move |color| {
                    vector(icon, 18.0, color)
                })
            });
            Signal::new(all.collect())
        },
        |all, _| NotificationStack::new(all.clone()).into(),
    )
}
