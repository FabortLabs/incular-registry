use crate::ui::wigggle::app_usage::AppUsage;
use incular::prelude::*;

pub fn preview() -> Widget {
    AppUsage::new(["9", "10", "11", "12", "13", "14"])
        .app("Mail", [12, 8, 20, 4, 0, 16])
        .app("Maps", [0, 22, 9, 0, 14, 6])
        .app("Music", [18, 10, 12, 26, 30, 8])
        .into()
}
