use crate::ui::cult::neumorph_button::{Intent, NeumorphButton};
use incular::prelude::*;

pub fn preview() -> Widget {
    Wrap::new([
        NeumorphButton::new("Save").on_press(|| {}),
        NeumorphButton::new("Share")
            .intent(Intent::Primary)
            .on_press(|| {}),
        NeumorphButton::new("Cancel")
            .intent(Intent::Light)
            .on_press(|| {}),
        NeumorphButton::new("Delete")
            .intent(Intent::Danger)
            .on_press(|| {}),
    ])
    .spacing(12.0)
    .run_spacing(12.0)
    .into()
}
