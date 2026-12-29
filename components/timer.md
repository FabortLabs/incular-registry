# Timer

Something that happens again and again while a widget is shown.

```sh
cargo incular add timer
```

- Works with incular 0.1.6
- Also adds: countdown

## ui/timer.rs

```rust
//! Something that happens again and again while a widget is shown.

use super::countdown::real_time;
use incular::{prelude::*, widgets::TweenAnimationBuilder};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Shows `child`, and calls `on_tick` after each `period` for as long as
/// `running` is true.
///
/// It follows the frames of the window, so it is right for what is on screen,
/// down to about a tenth of a second. Nothing ticks in a window that draws no
/// frames: read the clock where the total has to be right.
#[must_use]
pub fn every(
    period: Duration,
    running: Signal<bool>,
    on_tick: impl Fn() + 'static,
    child: impl Into<Widget>,
) -> Widget {
    let (child, on_tick) = (child.into(), Rc::new(on_tick));
    Widget::with_mounted_value(Laps::default, move |laps, context| {
        laps.count.get();
        if running.get() && !laps.busy.replace(true) {
            laps.forward.set(!laps.forward.get());
        }
        let goal = if laps.forward.get() { 1.0 } else { 0.0 };
        let (laps, running, on_tick) = (laps.clone(), running.clone(), on_tick.clone());
        TweenAnimationBuilder::new(goal, real_time(context, period), |_, _: f32, child| {
            child.unwrap_or_else(|| SizedBox::new().into())
        })
        .begin(0.0)
        .child(child.clone())
        .on_end(move || {
            laps.busy.set(false);
            laps.count.update(|count| *count = count.wrapping_add(1));
            if running.get_untracked() {
                on_tick();
            }
        })
        .into()
    })
}

/// An animation from 0 to 1 and back again, one way each period.
#[derive(Clone)]
struct Laps {
    forward: Rc<Cell<bool>>,
    busy: Rc<Cell<bool>>,
    /// Changes at the end of each, for the next one to start.
    count: Signal<u32>,
}

impl Default for Laps {
    fn default() -> Self {
        Self {
            forward: Rc::default(),
            busy: Rc::default(),
            count: Signal::new(0),
        }
    }
}
```
