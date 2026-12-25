# Key value

Pairs of names and values, such as variables or headers.

```sh
cargo incular add diceui/key_value
```

- Works with incular 0.1.6
- Also adds: button, icon, input, theme

## Usage

```rust
use crate::ui::diceui::key_value::KeyValue;
use incular::prelude::*;

pub fn preview() -> Widget {
    let pairs = [("HOST", "127.0.0.1"), ("PORT", "8080")];
    let list = KeyValue::new("Variable", pairs);
    SizedBox::new().width(420.0).child(list).into()
}
```

## Examples

### The same name twice

```rust
use crate::ui::diceui::key_value::KeyValue;
use incular::prelude::*;

pub fn twice() -> Widget {
    let pairs = [("Accept", "text/html"), ("Accept", "image/png")];
    let list = KeyValue::new("Header", pairs).most(4);
    SizedBox::new().width(420.0).child(list).into()
}
```

## ui/diceui/key_value.rs

```rust
//! Pairs of names and values, such as variables or headers.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::{cell::Cell, rc::Rc};

type OnChange = Rc<dyn Fn(&[(String, String)])>;

/// Text such as `NAME=value`, with a line for each, can be pasted into any
/// field for a name.
#[derive(Clone)]
pub struct KeyValue {
    names: String,
    pairs: Vec<(String, String)>,
    most: usize,
    on_change: Option<OnChange>,
}

#[derive(Clone)]
struct Pair {
    id: u32,
    name: TextEditingController,
    value: TextEditingController,
}

#[derive(Clone)]
struct Local {
    pairs: Signal<Vec<Pair>>,
    next: Rc<Cell<u32>>,
}

impl Pair {
    fn new(next: &Cell<u32>, name: &str, value: &str) -> Self {
        let id = next.get();
        next.set(id + 1);
        Self {
            id,
            name: TextEditingController::with_text(name),
            value: TextEditingController::with_text(value),
        }
    }
}

impl KeyValue {
    /// `names` says what the pairs are, such as "Header". The pairs are those
    /// it starts with.
    #[must_use]
    pub fn new<N: Into<String>, V: Into<String>>(
        names: impl Into<String>,
        pairs: impl IntoIterator<Item = (N, V)>,
    ) -> Self {
        let pairs = pairs.into_iter();
        Self {
            names: names.into(),
            pairs: pairs
                .map(|(name, value)| (name.into(), value.into()))
                .collect(),
            most: usize::MAX,
            on_change: None,
        }
    }

    /// How many pairs there can be.
    #[must_use]
    pub fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    /// Called with all pairs that have a name.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(&[(String, String)]) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn changed(&self, local: &Local) {
        let Some(on_change) = &self.on_change else {
            return;
        };
        let pairs = local.pairs.get_untracked();
        let pairs = pairs
            .iter()
            .map(|pair| (pair.name.text().trim().to_owned(), pair.value.text()))
            .filter(|(name, _)| !name.is_empty());
        on_change(&pairs.collect::<Vec<_>>());
    }

    /// Takes apart text with more than a name in it.
    fn typed(&self, local: &Local, id: u32, text: &str) {
        let mut parts = parse(text).into_iter();
        if let (true, Some((name, value))) = (text.contains('='), parts.next()) {
            let most = self.most;
            local.pairs.update(|pairs| {
                let Some(at) = pairs.iter().position(|pair| pair.id == id) else {
                    return;
                };
                pairs[at].name.set_text(name);
                pairs[at].value.set_text(value);
                let room = most.saturating_sub(pairs.len());
                let more = parts
                    .take(room)
                    .map(|(name, value)| Pair::new(&local.next, &name, &value));
                let more: Vec<Pair> = more.collect();
                let after = pairs.split_off(at + 1);
                pairs.extend(more);
                pairs.extend(after);
            });
        }
        self.changed(local);
    }

    fn row(&self, local: &Local, at: usize, pair: &Pair, twice: bool) -> Widget {
        let (names, number) = (&self.names, at + 1);
        let (list, own, id) = (self.clone(), local.clone(), pair.id);
        let name = Input::new(format!("{names} {number}"), pair.name.clone())
            .placeholder(names.clone())
            .invalid(twice)
            .on_change(move |text| list.typed(&own, id, &text));
        let (list, own) = (self.clone(), local.clone());
        let value = Input::new(format!("Value {number}"), pair.value.clone())
            .placeholder("Value")
            .on_change(move |_| list.changed(&own));
        let (list, own) = (self.clone(), local.clone());
        let remove = Button::icon(format!("Remove {number}"), |color| {
            icon(Glyph::Close, 16.0, color)
        })
        .variant(ButtonVariant::Ghost)
        .on_press(move || {
            own.pairs.update(|pairs| pairs.retain(|pair| pair.id != id));
            list.changed(&own);
        });
        let row = Row::new([
            Widget::from(Expanded::new(name)),
            Expanded::new(value).into(),
            remove.into(),
        ])
        .spacing(8.0);
        KeyedSubtree::new(ValueKey::new(id), row).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let pairs = local.pairs.get();
        let names: Vec<String> = pairs
            .iter()
            .map(|pair| pair.name.text().trim().to_owned())
            .collect();
        let twice = |at: usize| {
            let name = &names[at];
            !name.is_empty() && names[..at].contains(name)
        };
        let rows = pairs.iter().enumerate();
        let mut parts: Vec<Widget> = rows
            .map(|(at, pair)| self.row(local, at, pair, twice(at)))
            .collect();
        if (0..names.len()).any(twice) {
            let text = "Every name can be there only once.";
            let text = Text::new(text).style(Theme::small(theme.destructive_text()));
            parts.push(Semantics::new(text).live_region(true).into());
        }
        let own = local.clone();
        let add = Button::new("Add")
            .variant(ButtonVariant::Outline)
            .leading(|color| icon(Glyph::Plus, 14.0, color))
            .enabled(pairs.len() < self.most)
            .on_press(move || {
                let pair = Pair::new(&own.next, "", "");
                own.pairs.update(|pairs| pairs.push(pair));
            });
        parts.push(Align::new(Alignment::CENTER_LEFT, add).into());
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .into()
    }
}

/// The pairs in text with a line such as `NAME=value` for each. Quotes around
/// a value and lines that start with `#` are left out.
#[must_use]
pub fn parse(text: &str) -> Vec<(String, String)> {
    let lines = text.lines().map(str::trim);
    lines
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let line = line.strip_prefix("export ").unwrap_or(line);
            let (name, value) = line.split_once('=')?;
            let value = value.trim();
            let bare = ['"', '\''].iter().find_map(|quote| {
                let inside = value.strip_prefix(*quote)?;
                inside.strip_suffix(*quote)
            });
            Some((name.trim().to_owned(), bare.unwrap_or(value).to_owned()))
        })
        .collect()
}

impl From<KeyValue> for Widget {
    fn from(value: KeyValue) -> Self {
        let start = value.pairs.clone();
        Self::with_mounted_value(
            move || {
                let next = Rc::new(Cell::new(0));
                let pairs = start.iter();
                let pairs = pairs.map(|(name, value)| Pair::new(&next, name, value));
                let pairs = Signal::new(pairs.collect());
                Local { pairs, next }
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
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
