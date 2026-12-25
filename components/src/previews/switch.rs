use crate::ui::{label::Label, switch::Switch};
use incular::prelude::*;

pub fn preview() -> Widget {
    Switch::new("Wi-Fi", Signal::new(true)).into()
}

/// With a label
pub fn with_label() -> Widget {
    Row::new([
        Widget::from(Switch::new("Airplane mode", Signal::new(false))),
        Label::new("Airplane mode").into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}

/// Disabled
pub fn disabled() -> Widget {
    Row::new([
        Switch::new("Bluetooth", Signal::new(false)).enabled(false),
        Switch::new("Updates", Signal::new(true)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
