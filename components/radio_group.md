# Radio group

Radio buttons: pick exactly one of a few visible options.

```sh
cargo incular add radio_group
```

- Works with incular 0.1.6
- Also adds: icon, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::radio_group::{Radio, RadioGroup};
use incular::prelude::*;

pub fn preview() -> Widget {
    let density = Signal::new(Some("comfortable"));
    RadioGroup::new(
        "Density",
        density,
        [
            Radio::new("compact", "Compact"),
            Radio::new("comfortable", "Comfortable"),
            Radio::new("spacious", "Spacious"),
        ],
    )
    .into()
}
```

## Examples

### Nothing chosen

```rust
use crate::ui::radio_group::{Radio, RadioGroup};
use incular::prelude::*;

pub fn empty() -> Widget {
    RadioGroup::new(
        "Do you agree?",
        Signal::new(None),
        [Radio::new(true, "Yes"), Radio::new(false, "No")],
    )
    .into()
}
```

### Disabled

One choice that is not available. The arrow keys pass over it.

```rust
use crate::ui::radio_group::{Radio, RadioGroup};
use incular::prelude::*;

pub fn disabled() -> Widget {
    RadioGroup::new(
        "Delivery",
        Signal::new(Some("post")),
        [
            Radio::new("post", "By post"),
            Radio::new("courier", "By courier").enabled(false),
            Radio::new("pickup", "Pick it up"),
        ],
    )
    .into()
}
```

## ui/radio_group.rs

```rust
//! Radio buttons: pick exactly one of a few visible options.

use super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

const SIZE: f32 = 16.0;

/// A choice in a [`RadioGroup`].
#[derive(Clone, Debug)]
pub struct Radio<T> {
    value: T,
    label: String,
    enabled: bool,
}

impl<T> Radio<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            enabled: true,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Radio buttons bound to a signal you own.
#[derive(Clone)]
pub struct RadioGroup<T> {
    label: String,
    selected: Signal<Option<T>>,
    options: Rc<[Radio<T>]>,
    on_change: Option<Rc<dyn Fn(T)>>,
}

impl<T: Clone + PartialEq + 'static> RadioGroup<T> {
    /// `label` is the accessible name of the group; it is not drawn.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<Option<T>>,
        options: impl IntoIterator<Item = Radio<T>>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            options: options.into_iter().collect(),
            on_change: None,
        }
    }

    /// Called with the new value after the user picks an option.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(T) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn build(&self) -> Widget {
        let value = self.selected.get();
        let selected = self
            .options
            .iter()
            .position(|option| Some(&option.value) == value.as_ref());
        let choices = self.options.iter().map(|option| {
            let label = option.label.clone();
            let (signal, value) = (self.selected.clone(), option.value.clone());
            let on_change = self.on_change.clone();
            Choice {
                enabled: option.enabled,
                control: Rc::new(move |selected| control(&label, selected)),
                on_select: Rc::new(move || {
                    signal.set(Some(value.clone()));
                    if let Some(on_change) = &on_change {
                        on_change(value.clone());
                    }
                }),
            }
        });
        let group = RovingGroup::new(Direction::Vertical, choices, selected, |controls| {
            Column::new(controls)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(12.0)
                .into()
        });
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn control(label: &str, selected: bool) -> Pressable {
    let text = label.to_owned();
    Pressable::new(label, move |theme, state| {
        draw(theme, &text, selected, state)
    })
    .radius(4.0)
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(selected))
}

fn draw(theme: &Theme, label: &str, selected: bool, state: Interaction) -> Widget {
    let border = if selected { theme.primary } else { theme.input };
    let fill = if state.hovered && !selected {
        theme.accent
    } else {
        Color::TRANSPARENT
    };
    let mark: Widget = if selected {
        icon(Glyph::Dot, SIZE / 2.0, theme.primary)
    } else {
        SizedBox::shrink().into()
    };
    let circle = Container::new()
        .width(SIZE)
        .height(SIZE)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, border))
                .border_radius(BorderRadius::circular(SIZE / 2.0)),
        )
        .child(mark);
    let row = Row::new([
        circle.into(),
        Widget::from(Flexible::new(
            Text::new(label).style(Theme::label(theme.foreground)),
        )),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0);
    let padded = Padding::new(EdgeInsets::symmetric(0.0, 2.0), row);
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, padded).into()
}

impl<T: Clone + PartialEq + 'static> From<RadioGroup<T>> for Widget {
    fn from(value: RadioGroup<T>) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}
```
