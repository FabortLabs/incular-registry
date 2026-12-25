# Shortcuts dialog

All shortcuts of an app, in a dialog with a search field.

```sh
cargo incular add diceui/shortcuts_dialog
```

- Works with incular 0.1.6
- Also adds: dialog, input, kbd, option_list, scroll_area, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    diceui::shortcuts_dialog::{ShortcutGroup, ShortcutsDialog},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let start = open.clone();
    let button = Button::new("Keyboard shortcuts")
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            start.set(true);
        });
    let groups = [
        ShortcutGroup::new("Everywhere")
            .shortcut("Search", ["Ctrl", "K"])
            .shortcut("Settings", ["Ctrl", ","])
            .shortcut("This list", ["?"]),
        ShortcutGroup::new("Editor")
            .shortcut("Save", ["Ctrl", "S"])
            .shortcut("Find", ["Ctrl", "F"])
            .shortcut("Undo", ["Ctrl", "Z"])
            .shortcut("Do it again", ["Ctrl", "Shift", "Z"]),
    ];
    Column::new([
        Widget::from(button),
        ShortcutsDialog::new(open, groups).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

## ui/diceui/shortcuts_dialog.rs

```rust
//! All shortcuts of an app, in a dialog with a search field.

use super::super::{
    dialog::Dialog, input::Input, kbd::Kbd, option_list::matches, scroll_area::ScrollArea,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Shortcuts that belong together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortcutGroup {
    title: String,
    shortcuts: Vec<(String, Vec<String>)>,
}

impl ShortcutGroup {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            shortcuts: Vec::new(),
        }
    }

    /// Adds what the shortcut does and its keys.
    #[must_use]
    pub fn shortcut<K: Into<String>>(
        mut self,
        does: impl Into<String>,
        keys: impl IntoIterator<Item = K>,
    ) -> Self {
        let keys = keys.into_iter().map(Into::into).collect();
        self.shortcuts.push((does.into(), keys));
        self
    }
}

/// Open while the signal you own is true. Let the `?` key of your app set it.
#[derive(Clone)]
pub struct ShortcutsDialog {
    open: Signal<bool>,
    groups: Rc<[ShortcutGroup]>,
}

impl ShortcutsDialog {
    #[must_use]
    pub fn new(open: Signal<bool>, groups: impl IntoIterator<Item = ShortcutGroup>) -> Self {
        Self {
            open,
            groups: groups.into_iter().collect(),
        }
    }

    fn group(group: &ShortcutGroup, query: &str, theme: &Theme) -> Option<Widget> {
        let found = group.shortcuts.iter();
        let found = found.filter(|(does, _)| matches(does, query) || matches(&group.title, query));
        let rows: Vec<Widget> = found
            .map(|(does, keys)| {
                let does = Text::new(does.clone()).style(Theme::text(theme.popover_foreground));
                Container::new()
                    .padding(EdgeInsets::symmetric(0.0, 6.0))
                    .child(Row::new([
                        Widget::from(Expanded::new(does)),
                        Kbd::new(keys.iter().map(String::as_str)).into(),
                    ]))
                    .into()
            })
            .collect();
        if rows.is_empty() {
            return None;
        }
        let title = Theme::small(theme.muted_foreground).font_weight(FontWeight::MEDIUM);
        let title = Text::new(group.title.clone()).style(title);
        let title = Padding::new(
            EdgeInsets::only(0.0, 8.0, 0.0, 4.0),
            Semantics::new(title).header(true),
        );
        let group = Column::new(std::iter::once(title.into()).chain(rows))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Some(group.into())
    }

    fn list(&self, query: &str, theme: &Theme) -> Widget {
        let groups = self.groups.iter();
        let mut groups: Vec<Widget> = groups
            .filter_map(|group| Self::group(group, query, theme))
            .collect();
        if groups.is_empty() {
            let text =
                Text::new("No shortcut does that").style(Theme::text(theme.muted_foreground));
            let text = Padding::new(EdgeInsets::symmetric(0.0, 24.0), Center::new(text));
            groups.push(text.into());
        }
        Column::new(groups)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }
}

impl From<ShortcutsDialog> for Widget {
    fn from(value: ShortcutsDialog) -> Self {
        let open = value.open.clone();
        Dialog::new("Keyboard shortcuts", open)
            .content(move |_| {
                let value = value.clone();
                Self::with_mounted_value(TextEditingController::new, move |query, context| {
                    let theme = Theme::of(context);
                    let (value, text) = (value.clone(), query.clone());
                    let search =
                        Input::new("Search shortcuts", query.clone()).placeholder("Search");
                    let list = Builder::new(move |_| value.list(&text.text(), &theme));
                    let list = SizedBox::new().height(280.0).child(ScrollArea::new(list));
                    Column::new([Self::from(search), list.into()])
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Stretch)
                        .spacing(8.0)
                        .into()
                })
            })
            .into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
