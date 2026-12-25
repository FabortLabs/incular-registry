# Now

The current time, for widgets that show it.

```sh
cargo incular add now
```

- Works with incular 0.1.6
- Also adds: date, timer

## ui/now.rs

```rust
//! The current time, for widgets that show it.

use super::{date::Date, timer::every};
use incular::{
    prelude::*,
    time::{SystemTime, UNIX_EPOCH},
    widgets::BuildContext,
};
use std::{rc::Rc, time::Duration};

const DAY: i64 = 86_400;

/// A moment, and how far the clocks here are from UTC.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Now {
    unix: i64,
    offset: i32,
}

impl Now {
    /// The moment `unix` seconds after 1970 began in UTC, where clocks are
    /// `offset` seconds ahead.
    #[must_use]
    pub const fn new(unix: i64, offset: i32) -> Self {
        Self { unix, offset }
    }

    /// The time when it is called, by the clock of the system and the nearest
    /// [`TimeZone`]. Use [`now`] to follow it.
    #[must_use]
    pub fn of(context: &BuildContext<'_>) -> Self {
        let zone = context.depend_on::<TimeZone>().unwrap_or_default();
        Self::new(zone.unix(), zone.offset)
    }

    /// Seconds since 1970 in UTC, without leap seconds.
    #[must_use]
    pub const fn unix(self) -> i64 {
        self.unix
    }

    /// Seconds since 1970 by the clocks here.
    #[must_use]
    pub fn local(self) -> i64 {
        self.unix.saturating_add(self.offset.into())
    }

    /// How many seconds the clocks here are ahead of UTC.
    #[must_use]
    pub const fn offset(self) -> i32 {
        self.offset
    }

    /// The date here.
    #[must_use]
    pub fn date(self) -> Date {
        let days = i32::try_from(self.local().div_euclid(DAY)).unwrap_or(0);
        Date::new(1970, 1, 1).unwrap_or(Date::MIN).add_days(days)
    }
}

/// Builds with the current time, again each second.
#[must_use]
pub fn now(build: impl Fn(Now) -> Widget + 'static) -> Widget {
    /// Short enough that no second is skipped or late by much.
    const PERIOD: Duration = Duration::from_millis(200);
    let build = Rc::new(build);
    Widget::with_mounted_value(
        || (Signal::new(0_i64), Signal::new(true)),
        move |(second, running), context| {
            let zone = context.depend_on::<TimeZone>().unwrap_or_default();
            let (build, changed, second) = (build.clone(), second.clone(), second.clone());
            let shown = Builder::new(move |context| {
                changed.get();
                build(Now::of(context))
            });
            let tick = move || {
                let unix = zone.unix();
                if second.get_untracked() != unix {
                    second.set(unix);
                }
            };
            every(PERIOD, running.clone(), tick, shown)
        },
    )
}

/// How far clocks are from UTC, for all of an app.
///
/// The standard library does not know it. Ask the system, with the crate
/// `chrono` for example, and put this around the app. Without it, [`Now`] is
/// in UTC.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TimeZone {
    offset: i32,
    stopped: Option<i64>,
}

impl TimeZone {
    /// Clocks are `offset` seconds ahead of UTC.
    #[must_use]
    pub const fn new(offset: i32) -> Self {
        Self {
            offset,
            stopped: None,
        }
    }

    /// Stops the clock `unix` seconds after 1970, for tests and screenshots.
    #[must_use]
    pub const fn stopped_at(mut self, unix: i64) -> Self {
        self.stopped = Some(unix);
        self
    }

    fn unix(self) -> i64 {
        self.stopped.unwrap_or_else(|| {
            let since = SystemTime::now().duration_since(UNIX_EPOCH);
            since.map_or(0, |since| i64::try_from(since.as_secs()).unwrap_or(0))
        })
    }

    #[must_use]
    pub fn scope(self, child: impl Into<Widget>) -> Widget {
        Widget::environment_scope(self, child.into())
    }
}
```
