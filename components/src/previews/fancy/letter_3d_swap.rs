use crate::ui::fancy::letter_3d_swap::Letter3dSwap;
use incular::prelude::*;

pub fn preview() -> Widget {
    Letter3dSwap::new("Turn me over").into()
}

/// To the side
pub fn sideways() -> Widget {
    Letter3dSwap::new("Look around").sideways(true).into()
}
