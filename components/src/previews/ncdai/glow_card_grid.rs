use crate::ui::{
    ncdai::glow_card_grid::{GlowCard, GlowCardGrid},
    theme::hex,
};
use incular::prelude::*;

/// Move the pointer over the cards.
pub fn preview() -> Widget {
    let cards = [
        ("Ada Moreau", "@ada", 0xf4_3f_5e),
        ("Bo Lindqvist", "@bo", 0x0e_a5_e9),
        ("Chiara Ricci", "@chiara", 0xf5_9e_0b),
        ("Dev Anand", "@dev", 0x8b_5c_f6),
        ("Eun-ji Park", "@eunji", 0x10_b9_81),
        ("Femi Ade", "@femi", 0xec_48_99),
    ];
    let cards = cards.map(|(name, handle, color)| GlowCard::new(name, handle, hex(color)));
    GlowCardGrid::new(3, cards).into()
}
