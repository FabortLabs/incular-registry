# Countdown

Something that takes a set time and then calls back.

```sh
cargo incular add countdown
```

- Works with incular 0.1.6

## ui/countdown.rs

```rust
//! Something that takes a set time and then calls back.

use incular::{
    prelude::*,
    widgets::{BuildContext, TweenAnimationBuilder},
};
use std::time::Duration;

/// Builds with the part that is over, from 0 to 1, and calls `on_end` once
/// at 1.
///
/// It takes the whole `duration` even when the system asks for less motion:
/// somebody is meant to use that time.
#[must_use]
pub fn countdown(
    duration: Duration,
    on_end: impl Fn() + Clone + 'static,
    build: impl Fn(f32) -> Widget + Clone + 'static,
) -> Widget {
    Builder::new(move |context| {
        let duration = real_time(context, duration);
        let build = build.clone();
        TweenAnimationBuilder::new(1.0, duration, move |_, part, _| build(part))
            .begin(0.0)
            .curve(Curve::Linear)
            .on_end(on_end.clone())
            .into()
    })
    .into()
}

/// What to give an animation that has to take the whole `duration`, even when
/// the system asks for less motion.
#[must_use]
pub fn real_time(context: &BuildContext<'_>, duration: Duration) -> Duration {
    /// How much faster animations run when the system asks for less motion.
    const HURRY: u32 = 20;
    if context.disable_animations() {
        duration.saturating_mul(HURRY)
    } else {
        duration
    }
}

/// Shows `child` for `duration`, then calls `on_end`.
#[must_use]
pub fn pause(
    duration: Duration,
    child: impl Into<Widget>,
    on_end: impl Fn() + Clone + 'static,
) -> Widget {
    let child = child.into();
    countdown(duration, on_end, move |_| child.clone())
}
```
