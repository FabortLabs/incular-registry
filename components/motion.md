# Motion

Animations that run on and on, and values that glide to a new target.

```sh
cargo incular add motion
```

- Works with incular 0.1.6

## ui/motion.rs

```rust
//! Animations that run on and on, and values that glide to a new target.
//!
//! Both hold still for people who ask their system for less motion.

use incular::{
    core::{Lerp, Matrix4},
    prelude::*,
    widgets::TweenAnimationBuilder,
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Rebuilds a widget over and over with a phase that runs from 0 to 1.
#[derive(Clone)]
pub struct Looping {
    period: Duration,
    paused: bool,
    still: f32,
    build: Rc<dyn Fn(f32) -> Widget>,
}

impl Looping {
    /// One round takes `period`, which is fixed once the widget is shown.
    #[must_use]
    pub fn new(period: Duration, build: impl Fn(f32) -> Widget + 'static) -> Self {
        Self {
            period,
            paused: false,
            still: 0.0,
            build: Rc::new(build),
        }
    }

    /// Holds the animation where it is.
    #[must_use]
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// The phase shown to people who ask for less motion. The default is 0.
    #[must_use]
    pub fn still(mut self, phase: f32) -> Self {
        self.still = phase;
        self
    }
}

impl From<Looping> for Widget {
    fn from(value: Looping) -> Self {
        let period = value.period;
        Self::with_mounted_value_and_deactivate(
            move || (AnimationController::new(period), Rc::new(Cell::new(0))),
            move |(controller, revision), context| {
                if context.disable_animations() {
                    controller.stop();
                    return (value.build)(value.still);
                }
                if value.paused {
                    controller.stop();
                    return (value.build)(controller.value());
                }
                let (clock, build) = (controller.clone(), value.build.clone());
                Self::animation_ticker_repeating_with_retarget(
                    controller.clone(),
                    false,
                    revision.clone(),
                    None,
                    Self::stateful_builder(revision.clone(), move |_| build(clock.value())),
                )
            },
            |(controller, _)| controller.stop(),
        )
    }
}

/// Shows `target`, gliding there from `start` at first and from the value on
/// screen whenever the target changes.
#[must_use]
pub fn glide<T: Lerp + Clone + PartialEq + 'static>(
    start: T,
    target: T,
    duration: Duration,
    build: impl Fn(T) -> Widget + 'static,
) -> Widget {
    TweenAnimationBuilder::new(target, duration, move |_, value, _| build(value))
        .begin(start)
        .curve(Curve::EaseOut)
        .into()
}

/// Which of `count` equal steps `phase` is in, and how far through it.
#[must_use]
pub fn step(phase: f32, count: usize) -> (usize, f32) {
    let mut rest = phase * f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    let mut index = 0;
    while rest >= 1.0 && index + 1 < count {
        rest -= 1.0;
        index += 1;
    }
    (index, rest)
}

/// `child` turned in its middle around its upright and its level axis, in
/// radians, as an eye in front of it would see it.
#[must_use]
pub fn turned(child: Widget, upright: f32, level: f32) -> Widget {
    /// How near the eye is: things further back are smaller.
    const NEAR: f64 = 1.0 / 900.0;
    let mut eye = [0.0; 16];
    for place in [0, 5, 10, 15] {
        eye[place] = 1.0;
    }
    eye[11] = -NEAR;
    let seen = Matrix4::from_columns(eye)
        .multiply(Matrix4::rotation_x(level.into()))
        .multiply(Matrix4::rotation_y(upright.into()));
    let turned = Transform::from_matrix4(seen, child.clone());
    turned.map_or(child, |turned| turned.alignment(Alignment::CENTER).into())
}
```
