use crate::ui::{fancy::drifting_gradient::DriftingGradient, theme::hex};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let colors = [0x00f4_72b6, 0x0060_a5fa, 0x00fb_bf24, 0x00a7_8bfa];
    show(DriftingGradient::new(colors.map(hex)))
}

/// Slow and soft
pub fn soft() -> Widget {
    let colors = [0x0034_d399, 0x0038_bdf8, 0x0081_8cf8];
    show(
        DriftingGradient::new(colors.map(hex))
            .blur(70.0)
            .period(Duration::from_secs(40)),
    )
}

fn show(gradient: DriftingGradient) -> Widget {
    let gradient = SizedBox::new().width(420.0).height(220.0).child(gradient);
    ClipRRect::new(16.0, gradient).into()
}
