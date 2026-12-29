# Switch

An on/off switch.

```sh
cargo incular add switch
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::switch::Switch;
use incular::prelude::*;

pub fn preview() -> Widget {
    Switch::new("Wi-Fi", Signal::new(true)).into()
}
```

## Examples

### With a label

```rust
use crate::ui::{label::Label, switch::Switch};
use incular::prelude::*;

pub fn with_label() -> Widget {
    Row::new([
        Widget::from(Switch::new("Airplane mode", Signal::new(false))),
        Label::new("Airplane mode").into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
```

### Disabled

```rust
use crate::ui::switch::Switch;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Row::new([
        Switch::new("Bluetooth", Signal::new(false)).enabled(false),
        Switch::new("Updates", Signal::new(true)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
```

## ui/switch.rs

```rust
//! An on/off switch.

use super::{pressable::Pressable, theme::Theme};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

const WIDTH: f32 = 44.0;
const HEIGHT: f32 = 24.0;
const THUMB: f32 = 20.0;
const INSET: f32 = (HEIGHT - THUMB) / 2.0;

/// A switch bound to a signal you own.
#[derive(Clone)]
pub struct Switch {
    label: String,
    on: Signal<bool>,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(bool)>>,
}

impl Switch {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            on,
            enabled: true,
            on_change: None,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called with the new value after the user changes it.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
}

fn draw(theme: &Theme, on: bool, enabled: bool) -> Widget {
    const SLIDE: Duration = Duration::from_millis(150);
    let thumb = Container::new().width(THUMB).height(THUMB).decoration(
        BoxDecoration::new()
            .color(if on {
                theme.primary_foreground
            } else {
                theme.background
            })
            .border_radius(BorderRadius::circular(THUMB / 2.0)),
    );
    let track = AnimatedContainer::new(SLIDE)
        .width(WIDTH)
        .height(HEIGHT)
        .padding(EdgeInsets::all(INSET))
        .decoration(
            BoxDecoration::new()
                .color(if on { theme.primary } else { theme.input })
                .border_radius(BorderRadius::circular(HEIGHT / 2.0)),
        )
        .alignment(if on {
            Alignment::CENTER_RIGHT
        } else {
            Alignment::CENTER_LEFT
        })
        .child(thumb);
    Opacity::new(if enabled { 1.0 } else { 0.5 }, track).into()
}

impl From<Switch> for Widget {
    fn from(value: Switch) -> Self {
        Builder::new(move |_| {
            let on = value.on.get();
            let signal = value.on.clone();
            let on_change = value.on_change.clone();
            Pressable::new(value.label.clone(), move |theme, state| {
                draw(theme, on, state.enabled)
            })
            .enabled(value.enabled)
            .radius(HEIGHT / 2.0)
            .semantics(move |semantics| semantics.role(SemanticRole::Switch).toggled(on))
            .on_press(move || {
                signal.set(!on);
                if let Some(on_change) = &on_change {
                    on_change(!on);
                }
            })
            .into()
        })
        .into()
    }
}
```
