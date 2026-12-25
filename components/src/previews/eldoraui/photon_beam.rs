use crate::ui::{eldoraui::photon_beam::PhotonBeam, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    PhotonBeam::new().into()
}

/// Colours
pub fn colors() -> Widget {
    PhotonBeam::new()
        .colors(hex(0x001a_0b1f), hex(0x007e_22ce), hex(0x00f4_72b6))
        .count(24)
        .into()
}
