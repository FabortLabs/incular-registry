use crate::ui::eightbit::save_slots::{Save, SaveSlots};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Some(0)),
        |chosen, _| {
            let choose = chosen.clone();
            SaveSlots::new(
                "Load a game",
                [
                    Some(Save::new("Sir Brannoc", "Level 14, Salt Road", "12:40")),
                    Some(Save::new("Mira", "Level 3, Cellar", "01:15")),
                    None,
                ],
                chosen.get(),
                move |slot| {
                    choose.set(Some(slot));
                },
            )
            .into()
        },
    )
}
