use crate::ui::smoothui::mixing_rail::MixingRail;
use incular::prelude::*;

pub fn preview() -> Widget {
    let rail = MixingRail::new("Voice", Signal::new(64.0));
    SizedBox::new().width(320.0).child(rail).into()
}
