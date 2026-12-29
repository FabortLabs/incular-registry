use crate::ui::{cult::shadow_card::ShadowCard, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    ShadowCard::new("Field notes from the coast", "ISSUE 12", || {}).into()
}

/// Colors
pub fn colors() -> Widget {
    let colors = [0xc7_d2_fe, 0xba_e6_fd, 0x60_a5_fa, 0xa7_f3_d0].map(hex);
    ShadowCard::new("Letters from the north", "ISSUE 13", || {})
        .colors(colors)
        .into()
}
