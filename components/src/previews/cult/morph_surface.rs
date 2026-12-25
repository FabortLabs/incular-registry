use crate::ui::cult::morph_surface::MorphSurface;
use incular::prelude::*;

pub fn preview() -> Widget {
    MorphSurface::new("Ask something", |_| {}).into()
}
