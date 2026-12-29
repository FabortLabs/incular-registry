use crate::ui::wigggle::direction_pad::DirectionPad;
use incular::prelude::*;

pub fn preview() -> Widget {
    DirectionPad::new("Camera", |_way| {}).into()
}
