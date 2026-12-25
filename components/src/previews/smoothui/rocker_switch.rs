use crate::ui::smoothui::rocker_switch::RockerSwitch;
use incular::prelude::*;

pub fn preview() -> Widget {
    RockerSwitch::new("Pump", Signal::new(true)).into()
}
