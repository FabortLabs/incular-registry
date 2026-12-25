use crate::ui::smoothui::rocker_switch::RockerSwitch;
use incular::prelude::*;

pub fn preview() -> Widget {
    Row::new([
        RockerSwitch::new("Pump", Signal::new(true)),
        RockerSwitch::new("Heater", Signal::new(false)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0)
    .into()
}
