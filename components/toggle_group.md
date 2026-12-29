# Toggle group

A row of toggles, of which one or several can be on.

```sh
cargo incular add toggle_group
```

- Works with incular 0.1.6
- Also adds: roving, theme, toggle

## Usage

```rust
use crate::ui::toggle_group::{ToggleGroup, ToggleItem};
use incular::prelude::*;

pub fn preview() -> Widget {
    let alignment = Signal::new(Some("left"));
    ToggleGroup::single(
        "Alignment",
        alignment,
        [
            ToggleItem::new("left", "Left"),
            ToggleItem::new("center", "Center"),
            ToggleItem::new("right", "Right"),
        ],
    )
    .into()
}
```

## Examples

### Several at once

```rust
use crate::ui::toggle_group::{ToggleGroup, ToggleItem};
use incular::prelude::*;

pub fn multiple() -> Widget {
    let style = Signal::new(vec!["bold", "underline"]);
    ToggleGroup::multiple(
        "Style",
        style,
        [
            ToggleItem::new("bold", "Bold"),
            ToggleItem::new("italic", "Italic"),
            ToggleItem::new("underline", "Underline"),
        ],
    )
    .into()
}
```

### Icons

```rust
use crate::ui::{
    icon::{Glyph, icon},
    toggle_group::{ToggleGroup, ToggleItem},
};
use incular::prelude::*;

pub fn icons() -> Widget {
    ToggleGroup::single(
        "Appearance",
        Signal::new(Some("sun")),
        [
            ToggleItem::icon("sun", "Light", |color| icon(Glyph::Sun, 16.0, color)),
            ToggleItem::icon("moon", "Dark", |color| icon(Glyph::Moon, 16.0, color)),
        ],
    )
    .into()
}
```

### Disabled

```rust
use crate::ui::toggle_group::{ToggleGroup, ToggleItem};
use incular::prelude::*;

pub fn disabled() -> Widget {
    ToggleGroup::single(
        "Speed",
        Signal::new(Some(1)),
        [
            ToggleItem::new(1, "Normal"),
            ToggleItem::new(2, "Fast").enabled(false),
        ],
    )
    .into()
}
```

## ui/toggle_group.rs

```rust
//! A row of toggles, of which one or several can be on.

use super::{
    roving::{Direction, step},
    theme::Theme,
    toggle::ToggleFace,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{cell::RefCell, rc::Rc};

/// One toggle in a [`ToggleGroup`].
#[derive(Clone)]
pub struct ToggleItem<T> {
    value: T,
    face: ToggleFace,
    enabled: bool,
}

impl<T> ToggleItem<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            face: ToggleFace::text(label),
            enabled: true,
        }
    }

    /// Shows only an icon. `label` is its accessible name.
    #[must_use]
    pub fn icon(
        value: T,
        label: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
    ) -> Self {
        Self {
            value,
            face: ToggleFace::icon(label, icon),
            enabled: true,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Which toggles are on.
#[derive(Clone)]
enum On<T> {
    Single(Signal<Option<T>>),
    Multiple(Signal<Vec<T>>),
}

impl<T: Clone + PartialEq + 'static> On<T> {
    fn contains(&self, value: &T) -> bool {
        match self {
            Self::Single(on) => on.get().as_ref() == Some(value),
            Self::Multiple(on) => on.get().contains(value),
        }
    }

    fn toggle(&self, value: &T) {
        match self {
            Self::Single(on) => {
                let next = (on.get().as_ref() != Some(value)).then(|| value.clone());
                on.set(next);
            }
            Self::Multiple(on) => {
                let mut next = on.get();
                if next.contains(value) {
                    next.retain(|on| on != value);
                } else {
                    next.push(value.clone());
                }
                on.set(next);
            }
        }
    }
}

/// Toggles bound to a signal you own. The group is one Tab stop; the arrow
/// keys move between its toggles.
#[derive(Clone)]
pub struct ToggleGroup<T> {
    label: String,
    on: On<T>,
    items: Rc<[ToggleItem<T>]>,
}

/// What a mounted group keeps between builds.
struct Local {
    nodes: RefCell<Vec<FocusNode>>,
    /// The toggle used last, where Tab comes back to.
    current: Signal<Option<usize>>,
}

impl<T: Clone + PartialEq + 'static> ToggleGroup<T> {
    /// At most one toggle is on. `label` is the accessible name of the group.
    #[must_use]
    pub fn single(
        label: impl Into<String>,
        on: Signal<Option<T>>,
        items: impl IntoIterator<Item = ToggleItem<T>>,
    ) -> Self {
        Self {
            label: label.into(),
            on: On::Single(on),
            items: items.into_iter().collect(),
        }
    }

    /// Any number of toggles can be on. `label` is the accessible name of
    /// the group.
    #[must_use]
    pub fn multiple(
        label: impl Into<String>,
        on: Signal<Vec<T>>,
        items: impl IntoIterator<Item = ToggleItem<T>>,
    ) -> Self {
        Self {
            label: label.into(),
            on: On::Multiple(on),
            items: items.into_iter().collect(),
        }
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let nodes: Rc<[FocusNode]> = {
            let mut nodes = local.nodes.borrow_mut();
            nodes.resize_with(self.items.len(), FocusNode::new);
            nodes.iter().cloned().collect()
        };
        let enabled: Rc<[bool]> = self.items.iter().map(|item| item.enabled).collect();
        let on: Vec<bool> = self
            .items
            .iter()
            .map(|item| self.on.contains(&item.value))
            .collect();
        let usable = |index: &usize| enabled.get(*index) == Some(&true);
        let stop = local
            .current
            .get()
            .filter(usable)
            .or_else(|| (0..on.len()).find(|index| on[*index] && enabled[*index]))
            .or_else(|| (0..on.len()).find(usable));
        let toggles = self.items.iter().enumerate().map(|(index, item)| {
            let (state, value) = (self.on.clone(), item.value.clone());
            let (pressed, moved) = (local.current.clone(), local.current.clone());
            let (nodes, enabled) = (nodes.clone(), enabled.clone());
            item.face
                .clone()
                .into_pressable(on[index])
                .enabled(item.enabled)
                .focus_node(nodes[index].clone())
                .skip_traversal(stop != Some(index))
                .on_press(move || {
                    pressed.set(Some(index));
                    state.toggle(&value);
                })
                .on_key(move |event| {
                    let next = step(
                        event.code,
                        Some(index),
                        &enabled,
                        Direction::Horizontal,
                        text,
                    );
                    if let Some(next) = next {
                        moved.set(Some(next));
                        nodes[next].request_focus();
                    }
                    next.is_some()
                })
        });
        let row = Container::new()
            .padding(EdgeInsets::all(3.0))
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(
                Row::new(toggles)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(2.0),
            );
        Semantics::new(row)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl<T: Clone + PartialEq + 'static> From<ToggleGroup<T>> for Widget {
    fn from(value: ToggleGroup<T>) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                nodes: RefCell::default(),
                current: Signal::new(None),
            },
            move |local, context| value.build(local, context),
            |_| {},
        )
    }
}
```
