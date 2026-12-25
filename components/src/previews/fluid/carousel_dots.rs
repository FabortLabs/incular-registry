use crate::ui::{fluid::carousel_dots::CarouselDots, timer::every};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    CarouselDots::new(5, Signal::new(1)).into()
}

/// Filling up
///
/// You say how far, from the clock that moves your slides.
pub fn progress() -> Widget {
    let (progress, current) = (Signal::new(0.0), Signal::new(1));
    let dots = CarouselDots::new(5, current.clone()).progress(progress.clone());
    let tick = move || {
        let part = progress.get() + 0.04;
        progress.set(if part > 1.0 { 0.0 } else { part });
        if part > 1.0 {
            current.update(|current| *current = (*current + 1) % 5);
        }
    };
    every(Duration::from_millis(100), Signal::new(true), tick, dots)
}
