use crate::ui::wigggle::scratch_card::ScratchCard;
use incular::prelude::*;

pub fn preview() -> Widget {
    ScratchCard::new("Scratch for your code", "Scratch here", "TIDE25", || {}).into()
}
