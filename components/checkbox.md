# Checkbox

A checkbox with a clickable label.

```sh
cargo incular add checkbox
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    Checkbox::new("Accept the terms", Signal::new(true)).into()
}
```

## Examples

### Several

```rust
use crate::ui::checkbox::Checkbox;
use incular::prelude::*;

pub fn several() -> Widget {
    Column::new([
        Checkbox::new("Comments", Signal::new(true)),
        Checkbox::new("Mentions", Signal::new(true)),
        Checkbox::new("News", Signal::new(false)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
```

### Indeterminate

For a box over others, of which some are on.

```rust
use crate::ui::checkbox::Checkbox;
use incular::prelude::*;

pub fn indeterminate() -> Widget {
    Checkbox::new("Select all", Signal::new(false))
        .indeterminate(true)
        .into()
}
```

### Without a visible label

Where the place says what it is for, as in a table. Screen readers still say the label.

```rust
use crate::ui::checkbox::Checkbox;
use incular::prelude::*;

pub fn label_hidden() -> Widget {
    Checkbox::new("Select invoice 12", Signal::new(false))
        .label_hidden(true)
        .into()
}
```

### Disabled

```rust
use crate::ui::checkbox::Checkbox;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Column::new([
        Checkbox::new("Not available", Signal::new(false)).enabled(false),
        Checkbox::new("Always on", Signal::new(true)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
```

## ui/checkbox.rs

```rust
//! A checkbox with a clickable label.

use super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{prelude::*, semantics::CheckedState};
use std::rc::Rc;

const SIZE: f32 = 16.0;

/// A labelled checkbox bound to a signal you own.
#[derive(Clone)]
pub struct Checkbox {
    label: String,
    checked: Signal<bool>,
    label_hidden: bool,
    indeterminate: bool,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(bool)>>,
}

impl Checkbox {
    #[must_use]
    pub fn new(label: impl Into<String>, checked: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            checked,
            label_hidden: false,
            indeterminate: false,
            enabled: true,
            on_change: None,
        }
    }

    /// Leaves the label to assistive technology, for boxes in a table.
    #[must_use]
    pub fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    /// Shows a dash: some, not all, of what this box stands for is checked.
    /// A press checks it.
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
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

fn draw(theme: &Theme, label: Option<&str>, mark: Option<Glyph>, state: Interaction) -> Widget {
    let (fill, border) = match mark {
        Some(_) => (theme.primary, theme.primary),
        None if state.hovered => (theme.accent, theme.input),
        None => (Color::TRANSPARENT, theme.input),
    };
    let mark = mark.map_or_else(
        || SizedBox::shrink().into(),
        |glyph| icon(glyph, SIZE - 4.0, theme.primary_foreground),
    );
    let square = Container::new()
        .width(SIZE)
        .height(SIZE)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, border))
                .border_radius(BorderRadius::circular(4.0)),
        )
        .child(mark);
    let Some(label) = label else {
        // Large enough to hit.
        let area = Container::new().width(24.0).height(24.0);
        let area = area.alignment(Alignment::CENTER).child(square);
        return Opacity::new(if state.enabled { 1.0 } else { 0.5 }, area).into();
    };
    labelled(theme, square, label, state.enabled)
}

/// A control mark followed by its label.
fn labelled(theme: &Theme, mark: impl Into<Widget>, label: &str, enabled: bool) -> Widget {
    let row = Row::new([
        mark.into(),
        Flexible::new(Text::new(label).style(Theme::label(theme.foreground))).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0);
    let padded = Padding::new(EdgeInsets::symmetric(0.0, 2.0), row);
    Opacity::new(if enabled { 1.0 } else { 0.5 }, padded).into()
}

impl From<Checkbox> for Widget {
    fn from(value: Checkbox) -> Self {
        Builder::new(move |_| {
            let checked = value.checked.get();
            let (mark, state, next) = if value.indeterminate {
                (Some(Glyph::Minus), CheckedState::Indeterminate, true)
            } else if checked {
                (Some(Glyph::Check), CheckedState::Checked, false)
            } else {
                (None, CheckedState::Unchecked, true)
            };
            let signal = value.checked.clone();
            let on_change = value.on_change.clone();
            let label = (!value.label_hidden).then(|| value.label.clone());
            Pressable::new(value.label.clone(), move |theme, state| {
                draw(theme, label.as_deref(), mark, state)
            })
            .enabled(value.enabled)
            .radius(4.0)
            .semantics(move |semantics| semantics.role(SemanticRole::Checkbox).checked(state))
            .on_press(move || {
                signal.set(next);
                if let Some(on_change) = &on_change {
                    on_change(next);
                }
            })
            .into()
        })
        .into()
    }
}
```
