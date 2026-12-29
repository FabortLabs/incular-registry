use crate::ui::replay::Replay;
use crate::ui::{
    bklit::particle_line::{Arrival, ParticleLine},
    theme::hex,
};
use incular::prelude::*;

fn line() -> ParticleLine {
    let values = [
        ("Mon", 24.0),
        ("Tue", 38.0),
        ("Wed", 31.0),
        ("Thu", 52.0),
        ("Fri", 47.0),
        ("Sat", 68.0),
        ("Sun", 74.0),
    ];
    ParticleLine::new("Steps in hundreds", values)
}

pub fn preview() -> Widget {
    Replay::new(line).into()
}

/// A comet with a tail of embers
pub fn comet() -> Widget {
    Replay::new(|| line().arrival(Arrival::Comet)).into()
}

/// Dust that rises
pub fn stardust() -> Widget {
    let blues = [0x25_63_eb, 0x60_a5_fa, 0x81_8c_f8, 0x22_d3_ee].map(hex);
    Replay::new(move || line().arrival(Arrival::Stardust).colors(blues)).into()
}
