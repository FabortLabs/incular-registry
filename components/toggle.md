# Toggle

A button that stays pressed until it is pressed again.

```sh
cargo incular add toggle
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::toggle::Toggle;
use incular::prelude::*;

pub fn preview() -> Widget {
    Toggle::new("Bold", Signal::new(true)).into()
}
```

## Examples

### Icon

```rust
use crate::ui::{
    icon::{Glyph, icon},
    toggle::Toggle,
};
use incular::prelude::*;

pub fn with_icon() -> Widget {
    Toggle::icon("Favourite", Signal::new(false), |color| {
        icon(Glyph::Star, 16.0, color)
    })
    .into()
}
```

### Disabled

```rust
use crate::ui::toggle::Toggle;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Toggle::new("Locked", Signal::new(false))
        .enabled(false)
        .into()
}
```

## ui/toggle.rs

```rust
//! A button that stays pressed until it is pressed again.

use super::{
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Builds an icon in the content colour.
type IconBuilder = Rc<dyn Fn(Color) -> Widget>;

/// What a toggle shows. Also the look of the items of a toggle group.
#[derive(Clone)]
pub struct ToggleFace {
    label: String,
    icon: Option<IconBuilder>,
}

impl ToggleFace {
    /// Shows `label`.
    #[must_use]
    pub fn text(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
        }
    }

    /// Shows only an icon. `label` is its accessible name.
    #[must_use]
    pub fn icon(label: impl Into<String>, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        Self {
            label: label.into(),
            icon: Some(Rc::new(icon)),
        }
    }

    /// The control, without what it does.
    #[must_use]
    pub fn into_pressable(self, on: bool) -> Pressable {
        Pressable::new(self.label.clone(), move |theme, state| {
            self.draw(theme, on, state)
        })
        .semantics(move |semantics| semantics.toggled(on))
    }

    fn draw(&self, theme: &Theme, on: bool, state: Interaction) -> Widget {
        let color = if on || state.hovered {
            theme.accent_foreground
        } else {
            theme.muted_foreground
        };
        let (fill, border) = if on {
            (theme.accent, theme.input)
        } else if state.hovered {
            (theme.accent, Color::TRANSPARENT)
        } else {
            (Color::TRANSPARENT, Color::TRANSPARENT)
        };
        let (content, padding) = self.icon.as_ref().map_or_else(
            || {
                let text = Text::new(self.label.clone())
                    .style(Theme::label(color))
                    .max_lines(Some(1));
                (text.into(), 12.0)
            },
            |icon| (icon(color), 9.0),
        );
        let face = Container::new()
            .height(36.0)
            .padding(EdgeInsets::symmetric(padding, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Row::new([content]).main_axis_size(MainAxisSize::Min));
        Opacity::new(if state.enabled { 1.0 } else { 0.5 }, face).into()
    }
}

/// A toggle bound to a signal you own.
#[derive(Clone)]
pub struct Toggle {
    face: ToggleFace,
    on: Signal<bool>,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(bool)>>,
}

impl Toggle {
    #[must_use]
    pub fn new(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self::with_face(ToggleFace::text(label), on)
    }

    /// Shows only an icon. `label` is its accessible name.
    #[must_use]
    pub fn icon(
        label: impl Into<String>,
        on: Signal<bool>,
        icon: impl Fn(Color) -> Widget + 'static,
    ) -> Self {
        Self::with_face(ToggleFace::icon(label, icon), on)
    }

    fn with_face(face: ToggleFace, on: Signal<bool>) -> Self {
        Self {
            face,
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

impl From<Toggle> for Widget {
    fn from(value: Toggle) -> Self {
        Builder::new(move |_| {
            let on = value.on.get();
            let (signal, on_change) = (value.on.clone(), value.on_change.clone());
            value
                .face
                .clone()
                .into_pressable(on)
                .enabled(value.enabled)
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
