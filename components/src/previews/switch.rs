use crate::ui::switch::Switch;
use incular::prelude::*;

pub fn preview() -> Widget {
    let wifi = Signal::new(true);
    let bluetooth = Signal::new(false);
    Row::new([
        Switch::new("Wi-Fi", wifi),
        Switch::new("Bluetooth", bluetooth),
        Switch::new("Not available", Signal::new(false)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
