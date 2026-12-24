use crate::ui::eightbit::hud_bar::{HudBar, HudKind};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        HudBar::new(HudKind::Health, 72.0, 100.0),
        HudBar::new(HudKind::Mana, 30.0, 80.0),
        HudBar::new(HudKind::Experience, 640.0, 1000.0).segments(0),
        HudBar::new(HudKind::Health, 15.0, 100.0).label("Dragon"),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
