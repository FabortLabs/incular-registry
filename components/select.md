# Select

A field that picks one of several options.

```sh
cargo incular add select
```

- Works with incular 0.1.6
- Also adds: icon, list_popup, pressable, theme

## Usage

```rust
use crate::ui::select::{Select, SelectOption};
use incular::prelude::*;

pub fn preview() -> Widget {
    let fruit = Signal::new(Some("banana"));
    Container::new()
        .width(200.0)
        .child(
            Select::new(
                "Fruit",
                fruit,
                [
                    SelectOption::new("apple", "Apple"),
                    SelectOption::new("banana", "Banana"),
                    SelectOption::new("cherry", "Cherry").enabled(false),
                    SelectOption::new("mango", "Mango"),
                ],
            )
            .placeholder("Pick a fruit"),
        )
        .into()
}

/// Nothing chosen
pub fn placeholder() -> Widget {
    let theme = Signal::new(None);
    let select = Select::new(
        "Appearance",
        theme,
        [
            SelectOption::new("light", "Light"),
            SelectOption::new("dark", "Dark"),
            SelectOption::new("system", "System"),
        ],
    )
    .placeholder("Choose one");
    SizedBox::new().width(200.0).child(select).into()
}
```

## Examples

### Nothing chosen

```rust
use crate::ui::select::{Select, SelectOption};
use incular::prelude::*;

pub fn placeholder() -> Widget {
    let theme = Signal::new(None);
    let select = Select::new(
        "Appearance",
        theme,
        [
            SelectOption::new("light", "Light"),
            SelectOption::new("dark", "Dark"),
            SelectOption::new("system", "System"),
        ],
    )
    .placeholder("Choose one");
    SizedBox::new().width(200.0).child(select).into()
}
```

### Many options

The list scrolls, and typing jumps to an option.

```rust
use crate::ui::select::{Select, SelectOption};
use incular::prelude::*;

pub fn many() -> Widget {
    let hours = (0..24_u8).map(|hour| SelectOption::new(hour, format!("{hour:02}:00")));
    let select = Select::new("Start", Signal::new(Some(9)), hours);
    SizedBox::new().width(200.0).child(select).into()
}
```

### Disabled

```rust
use crate::ui::select::{Select, SelectOption};
use incular::prelude::*;

pub fn disabled() -> Widget {
    let select = Select::new(
        "Currency",
        Signal::new(Some("eur")),
        [SelectOption::new("eur", "Euro")],
    )
    .enabled(false);
    SizedBox::new().width(200.0).child(select).into()
}
```

## ui/select.rs

```rust
//! A field that picks one of several options.

use super::{
    icon::{Glyph, icon},
    list_popup::{ListItem, ListPopup, ListRow},
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// The room kept for the check mark next to the chosen option.
const CHECK: f32 = 16.0;

/// A choice in a [`Select`].
#[derive(Clone, Debug)]
pub struct SelectOption<T> {
    value: T,
    label: String,
    enabled: bool,
}

impl<T> SelectOption<T> {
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

/// A select bound to a signal you own. `None` shows the placeholder.
#[derive(Clone)]
pub struct Select<T> {
    label: String,
    selected: Signal<Option<T>>,
    options: Rc<[SelectOption<T>]>,
    placeholder: String,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(T)>>,
}

impl<T: Clone + PartialEq + 'static> Select<T> {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<Option<T>>,
        options: impl IntoIterator<Item = SelectOption<T>>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            options: options.into_iter().collect(),
            placeholder: String::new(),
            enabled: true,
            on_change: None,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called with the new value after the user picks an option.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(T) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn row(&self, option: &SelectOption<T>, chosen: bool) -> ListRow {
        let selected = self.selected.clone();
        let on_change = self.on_change.clone();
        let value = option.value.clone();
        let label = option.label.clone();
        ListRow::Item(ListItem {
            label: option.label.clone(),
            enabled: option.enabled,
            describe: Rc::new(move |semantics| {
                semantics.role(SemanticRole::ListItem).selected(chosen)
            }),
            draw: Rc::new(move |theme, highlighted| {
                draw_option(theme, &label, chosen, highlighted)
            }),
            on_choose: Rc::new(move || {
                selected.set(Some(value.clone()));
                if let Some(on_change) = &on_change {
                    on_change(value.clone());
                }
            }),
        })
    }
}

fn draw_option(theme: &Theme, label: &str, chosen: bool, highlighted: bool) -> Widget {
    let color = if highlighted {
        theme.accent_foreground
    } else {
        theme.popover_foreground
    };
    let mark: Widget = if chosen {
        icon(Glyph::Check, CHECK, color)
    } else {
        SizedBox::new().width(CHECK).into()
    };
    Row::new([
        Text::new(label)
            .style(Theme::text(color))
            .max_lines(Some(1))
            .into(),
        mark,
    ])
    .main_axis_alignment(MainAxisAlignment::SpaceBetween)
    .spacing(16.0)
    .into()
}

fn draw_field(theme: &Theme, value: Option<&str>, placeholder: &str, state: Interaction) -> Widget {
    let (text, color) = value.map_or((placeholder, theme.muted_foreground), |value| {
        (value, theme.foreground)
    });
    let content = Row::new([
        Widget::from(Expanded::new(
            Text::new(text)
                .style(Theme::text(color))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
        )),
        icon(Glyph::ChevronDown, 16.0, theme.muted_foreground),
    ])
    .spacing(8.0);
    let field = Container::new()
        .height(36.0)
        .padding(EdgeInsets::symmetric(12.0, 0.0))
        .decoration(
            BoxDecoration::new()
                .color(if state.hovered {
                    theme.accent
                } else {
                    theme.background
                })
                .border(Border::new(1.0, theme.input))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(content);
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, field).into()
}

impl<T: Clone + PartialEq + 'static> From<Select<T>> for Widget {
    fn from(value: Select<T>) -> Self {
        Builder::new(move |_| {
            let selected = value.selected.get();
            let chosen = value
                .options
                .iter()
                .position(|option| Some(&option.value) == selected.as_ref());
            let rows: Vec<ListRow> = value
                .options
                .iter()
                .enumerate()
                .map(|(index, option)| value.row(option, chosen == Some(index)))
                .collect();
            let shown = chosen.map(|index| value.options[index].label.clone());
            let (label, placeholder, enabled) = (
                value.label.clone(),
                value.placeholder.clone(),
                value.enabled,
            );
            ListPopup::new(
                move |_| {
                    let spoken = shown.clone().unwrap_or_else(|| placeholder.clone());
                    let (shown, placeholder) = (shown.clone(), placeholder.clone());
                    Pressable::new(label.clone(), move |theme, state| {
                        draw_field(theme, shown.as_deref(), &placeholder, state)
                    })
                    .enabled(enabled)
                    .semantics(move |semantics| semantics.value(spoken.clone()))
                },
                rows,
            )
            .selected(chosen)
            .match_width(true)
            .role(SemanticRole::List)
            .into()
        })
        .into()
    }
}
```
