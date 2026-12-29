use crate::ui::cult::halo_button::HaloButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    let working = Signal::new(false);
    let start = working.clone();
    HaloButton::new("Generate", working)
        .busy("Generating")
        .on_press(move || {
            start.set(true);
        })
        .into()
}

/// Working
pub fn working() -> Widget {
    HaloButton::new("Generate", Signal::new(true))
        .busy("Generating")
        .into()
}
