use crate::ui::{badge::Badge, fancy::screensaver::Screensaver};
use incular::prelude::*;

pub fn preview() -> Widget {
    Screensaver::new(Badge::new("Be right back")).into()
}
