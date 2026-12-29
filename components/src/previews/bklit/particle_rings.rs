use crate::ui::bklit::particle_rings::{Goal, ParticleRings};
use crate::ui::replay::Replay;
use incular::prelude::*;

pub fn preview() -> Widget {
    Replay::new(|| {
        let goals = [
            Goal::new("Move", 420.0, 500.0),
            Goal::new("Exercise", 22.0, 30.0),
            Goal::new("Stand", 7.0, 12.0),
        ];
        ParticleRings::new("Activity today", goals)
    })
    .into()
}
