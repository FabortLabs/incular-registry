use crate::ui::{
    kibo::spinners::{KindSpinner, SpinnerKind},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let kinds = [
        SpinnerKind::Throbber,
        SpinnerKind::Pinwheel,
        SpinnerKind::Track,
        SpinnerKind::Ellipsis,
        SpinnerKind::Ripple,
        SpinnerKind::Bars,
        SpinnerKind::Infinite,
    ];
    let spinners = kinds.map(|kind| KindSpinner::new("Loading", kind));
    Row::new(spinners)
        .main_axis_size(MainAxisSize::Min)
        .spacing(24.0)
        .into()
}

/// Size and color
pub fn size() -> Widget {
    KindSpinner::new("Loading", SpinnerKind::Infinite)
        .size(72.0)
        .color(hex(0x7c_3a_ed))
        .into()
}
