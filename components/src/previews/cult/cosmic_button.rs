use crate::ui::cult::cosmic_button::CosmicButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    CosmicButton::new("Look up tonight", || {}).into()
}
