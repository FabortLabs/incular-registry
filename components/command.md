# Command

A command palette: a search field over a list of actions.

```sh
cargo incular add command
```

- Works with incular 0.1.6
- Also adds: input, option_list, theme

## Usage

```rust
use crate::ui::{command::Command, option_list::ListOption};
use incular::prelude::*;

pub fn preview() -> Widget {
    let last = Signal::new("");
    let action = |group: &str, label: &'static str, keys: &str| {
        let last = last.clone();
        ListOption {
            group: Some(group.into()),
            hint: Some(keys.into()),
            ..ListOption::new(label, move || {
                last.set(label);
            })
        }
    };
    Command::new(
        "Commands",
        [
            action("File", "New file", "Ctrl N"),
            action("File", "Open folder", "Ctrl O"),
            action("View", "Toggle sidebar", "Ctrl B"),
            action("View", "Zoom in", "Ctrl +"),
        ],
    )
    .placeholder("Type a command")
    .into()
}
```

## Examples

### Without groups

`empty` is what it says when nothing fits.

```rust
use crate::ui::{command::Command, option_list::ListOption};
use incular::prelude::*;

pub fn plain() -> Widget {
    Command::new(
        "Go to",
        ["Inbox", "Calendar", "Settings"].map(|page| ListOption::new(page, || {})),
    )
    .placeholder("Where to?")
    .empty("No such page.")
    .into()
}
```

## ui/command.rs

```rust
//! A command palette: a search field over a list of actions.

use super::{
    input::Input,
    option_list::{ListOption, OptionList, OptionListState},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// A panel that finds and runs actions. Put it in a page, or in a dialog
/// that a shortcut of your app opens.
#[derive(Clone)]
pub struct Command {
    label: String,
    actions: Rc<[ListOption]>,
    placeholder: String,
    empty: String,
}

/// The state one mounted palette keeps between builds.
#[derive(Clone)]
struct Local {
    query: TextEditingController,
    list: OptionListState,
}

impl Command {
    /// `label` is the accessible name. Actions of a group have to be next to
    /// each other.
    #[must_use]
    pub fn new(label: impl Into<String>, actions: impl IntoIterator<Item = ListOption>) -> Self {
        Self {
            label: label.into(),
            actions: actions.into_iter().collect(),
            placeholder: "Search".into(),
            empty: "No results".into(),
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shown when no action matches.
    #[must_use]
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let list = OptionList::new(
            self.actions.iter().cloned(),
            &local.query.text(),
            local.list.clone(),
        )
        .empty(self.empty.clone());
        let (keys, state) = (list.clone(), local.list.clone());
        let search = Input::new(self.label.clone(), local.query.clone())
            .placeholder(self.placeholder.clone())
            // The best match is ready for Enter.
            .on_change(move |_| state.highlight(Some(0)))
            .on_key(move |event| keys.on_search_key(event));
        Container::new()
            .decoration(theme.popover_decoration())
            .child(
                Column::new([
                    Widget::from(Padding::new(EdgeInsets::all(8.0), search)),
                    Container::new().height(1.0).color(theme.border).into(),
                    list.view(&self.label, theme),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch),
            )
            .into()
    }
}

impl From<Command> for Widget {
    fn from(value: Command) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                query: TextEditingController::new(),
                list: OptionListState::default(),
            },
            move |local, context| value.build(local, &Theme::of(context)),
            |_| {},
        )
    }
}
```
