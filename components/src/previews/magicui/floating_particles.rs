use crate::ui::magicui::floating_particles::FloatingParticles;
use incular::prelude::*;

pub fn preview() -> Widget {
    FloatingParticles::new().into()
}
