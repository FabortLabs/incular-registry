# Tabs

Tabs that switch between panels.

```sh
cargo incular add tabs
```

- Works with incular 0.1.6
- Also adds: pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::{card::Card, tabs::{Tab, Tabs}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let page = Signal::new("account");
    Tabs::new(
        "Settings",
        page,
        [
            Tab::new("account", "Account", || {
                Card::new()
                    .title("Account")
                    .description("Your name and email address.")
                    .into()
            }),
            Tab::new("password", "Password", || {
                Card::new()
                    .title("Password")
                    .description("Changing it signs out your other devices.")
                    .into()
            }),
            Tab::new("billing", "Billing", || SizedBox::shrink().into()).enabled(false),
        ],
    )
    .into()
}
```

## Examples

### Disabled

The arrow keys pass over it.

```rust
use crate::ui::{badge::Badge, tabs::{Tab, Tabs}};
use incular::prelude::*;

pub fn disabled() -> Widget {
    let panel = |text: &'static str| move || Badge::new(text).into();
    Tabs::new(
        "Reports",
        Signal::new(1),
        [
            Tab::new(1, "This week", panel("Seven days")),
            Tab::new(2, "This year", panel("Twelve months")),
            Tab::new(3, "Compare", panel("")).enabled(false),
        ],
    )
    .into()
}
```

## ui/tabs.rs

```rust
//! Tabs that switch between panels.

use super::{
    pressable::{Interaction, Pressable},
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// One tab and the panel it shows.
#[derive(Clone)]
pub struct Tab<T> {
    value: T,
    label: String,
    enabled: bool,
    panel: Rc<dyn Fn() -> Widget>,
}

impl<T> Tab<T> {
    /// `panel` is built while the tab is selected.
    #[must_use]
    pub fn new(value: T, label: impl Into<String>, panel: impl Fn() -> Widget + 'static) -> Self {
        Self {
            value,
            label: label.into(),
            enabled: true,
            panel: Rc::new(panel),
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Tabs bound to a signal you own.
#[derive(Clone)]
pub struct Tabs<T> {
    label: String,
    selected: Signal<T>,
    tabs: Rc<[Tab<T>]>,
}

impl<T: Clone + PartialEq + 'static> Tabs<T> {
    /// `label` is the accessible name of the row of tabs.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<T>,
        tabs: impl IntoIterator<Item = Tab<T>>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            tabs: tabs.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let value = self.selected.get();
        let selected = self.tabs.iter().position(|tab| tab.value == value);
        let choices = self.tabs.iter().map(|tab| {
            let label = tab.label.clone();
            let (signal, value) = (self.selected.clone(), tab.value.clone());
            Choice {
                enabled: tab.enabled,
                control: Rc::new(move |selected| control(&label, selected)),
                on_select: Rc::new(move || {
                    signal.set(value.clone());
                }),
            }
        });
        let decoration = BoxDecoration::new()
            .color(theme.muted)
            .border_radius(BorderRadius::circular(theme.radius));
        let row = RovingGroup::new(Direction::Horizontal, choices, selected, move |controls| {
            Container::new()
                .padding(EdgeInsets::all(4.0))
                .decoration(decoration.clone())
                .child(Row::new(controls).main_axis_size(MainAxisSize::Min))
                .into()
        });
        let mut children: Vec<Widget> = vec![
            Semantics::new(row)
                .role(SemanticRole::TabList)
                .label(self.label.clone())
                .container(true)
                .explicit_child_nodes(true)
                .into(),
        ];
        children.extend(selected.map(|index| {
            let tab = &self.tabs[index];
            // A key per tab: one panel's state must not leak into the next.
            KeyedSubtree::new(
                ValueKey::new(index),
                Semantics::new((tab.panel)())
                    .role(SemanticRole::TabPanel)
                    .label(tab.label.clone())
                    .container(true)
                    .explicit_child_nodes(true),
            )
            .into()
        }));
        Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
    }
}

fn control(label: &str, selected: bool) -> Pressable {
    let text = label.to_owned();
    Pressable::new(label, move |theme, state| {
        draw(theme, &text, selected, state)
    })
    .semantics(move |semantics| semantics.role(SemanticRole::Tab).selected(selected))
}

fn draw(theme: &Theme, label: &str, selected: bool, state: Interaction) -> Widget {
    let color = if selected || state.hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let fill = if selected {
        theme.background
    } else {
        Color::TRANSPARENT
    };
    let tab = Container::new()
        .height(28.0)
        .padding(EdgeInsets::symmetric(12.0, 0.0))
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border_radius(BorderRadius::circular(theme.radius - 2.0)),
        )
        .child(
            Row::new([Text::new(label)
                .style(Theme::label(color))
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        );
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, tab).into()
}

impl<T: Clone + PartialEq + 'static> From<Tabs<T>> for Widget {
    fn from(value: Tabs<T>) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
