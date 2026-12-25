# Mention

A field in which `@` offers people to mention.

```sh
cargo incular add diceui/mention
```

- Works with incular 0.1.6
- Also adds: input, option_list, popup, theme

## Usage

```rust
use crate::ui::diceui::mention::Mention;
use incular::prelude::*;

pub fn preview() -> Widget {
    let people = [
        "Ada Lovelace",
        "Alan Turing",
        "Grace Hopper",
        "Linus Torvalds",
    ];
    let field = Mention::new("Comment", TextEditingController::new(), people)
        .placeholder("Type @ to mention someone")
        .lines(3, 6);
    SizedBox::new().width(320.0).child(field).into()
}
```

## Examples

### Another sign

```rust
use crate::ui::diceui::mention::Mention;
use incular::prelude::*;

pub fn channels() -> Widget {
    let channels = ["general", "design", "releases", "random"];
    let field = Mention::new("Message", TextEditingController::new(), channels)
        .placeholder("Type # for a channel")
        .sign('#');
    SizedBox::new().width(320.0).child(field).into()
}
```

## ui/diceui/mention.rs

```rust
//! A field in which `@` offers people to mention.

use super::super::{
    input::Input,
    option_list::{ListOption, OptionList, OptionListState},
    popup::{Popup, PopupWidth},
    theme::Theme,
};
use incular::{prelude::*, text::TextSelection, widgets::BuildContext};
use std::{ops::Range, rc::Rc};

/// Type `@` and some letters of a name. Up and Down go through the names and
/// Enter takes one.
#[derive(Clone)]
pub struct Mention {
    label: String,
    text: TextEditingController,
    people: Rc<[String]>,
    placeholder: String,
    sign: char,
    lines: (usize, usize),
}

#[derive(Clone)]
struct Local {
    popup: MenuController,
    list: OptionListState,
    /// Where the name that is being typed is, with its sign.
    typed: Signal<Option<Range<usize>>>,
}

impl Mention {
    #[must_use]
    pub fn new<S: Into<String>>(
        label: impl Into<String>,
        text: TextEditingController,
        people: impl IntoIterator<Item = S>,
    ) -> Self {
        Self {
            label: label.into(),
            text,
            people: people.into_iter().map(Into::into).collect(),
            placeholder: String::new(),
            sign: '@',
            lines: (1, 1),
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The sign that offers the names, such as `#` for channels.
    #[must_use]
    pub fn sign(mut self, sign: char) -> Self {
        self.sign = sign;
        self
    }

    /// How many lines the field has at least and at most.
    #[must_use]
    pub fn lines(mut self, min: usize, max: usize) -> Self {
        self.lines = (min, max);
        self
    }

    fn options(&self, local: &Local) -> OptionList {
        let typed = local.typed.get();
        let text = self.text.text();
        let query = typed
            .and_then(|typed| text.get(typed.start + self.sign.len_utf8()..typed.end))
            .unwrap_or_default();
        let options = self.people.iter().map(|person| {
            let (own, local, name) = (self.clone(), local.clone(), person.clone());
            ListOption::new(person.clone(), move || own.take(&local, &name))
        });
        OptionList::new(options, query, local.list.clone()).empty("Nobody has that name")
    }

    fn take(&self, local: &Local, name: &str) {
        let Some(typed) = local.typed.get_untracked() else {
            return;
        };
        let mut text = self.text.text();
        if text.get(typed.clone()).is_none() {
            return;
        }
        let mention = format!("{}{name} ", self.sign);
        let caret = typed.start + mention.len();
        text.replace_range(typed, &mention);
        self.text.set_text(text);
        self.text.set_selection(TextSelection {
            base: caret,
            extent: caret,
        });
        local.typed.set(None);
        local.popup.close();
    }

    fn typed(&self, local: &Local) {
        let caret = self.text.selection().extent;
        let typed = mention_at(&self.text.text(), caret, self.sign);
        if typed.is_some() {
            local.list.highlight(Some(0));
            if !local.popup.is_open() {
                local.popup.open(None);
            }
        } else if local.popup.is_open() {
            local.popup.close();
        }
        local.typed.set(typed);
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let (change, keys) = (self.clone(), self.clone());
        let (seen, own) = (local.clone(), local.clone());
        let input = Input::new(self.label.clone(), self.text.clone())
            .placeholder(self.placeholder.clone())
            .lines(self.lines.0, self.lines.1)
            .on_change(move |_| change.typed(&seen))
            .on_key(move |event| {
                if !own.popup.is_open() {
                    return false;
                }
                if event.code == Code::Escape {
                    own.popup.close();
                    return true;
                }
                keys.options(&own).on_key(event)
            });
        let (own, list) = (self.clone(), local.clone());
        let closed = local.typed.clone();
        Popup::new(local.popup.clone(), input, move |context| {
            let theme = Theme::of(context);
            let (own, list) = (own.clone(), list.clone());
            let names = Builder::new(move |_| own.options(&list).view("People", &theme));
            Container::new()
                .decoration(theme.popover_decoration())
                .child(names)
                .into()
        })
        .width(PopupWidth::Anchor)
        .on_close(move || {
            closed.set(None);
        })
        .build(context)
    }
}

/// Where the mention at `caret` is, if one is being typed there.
#[must_use]
pub fn mention_at(text: &str, caret: usize, sign: char) -> Option<Range<usize>> {
    let before = text.get(..caret)?;
    let start = before.rfind(sign)?;
    let typed = &before[start + sign.len_utf8()..];
    // `ada@example.com` mentions nobody.
    let free = before[..start]
        .chars()
        .next_back()
        .is_none_or(char::is_whitespace);
    (free && !typed.contains(char::is_whitespace)).then_some(start..caret)
}

impl From<Mention> for Widget {
    fn from(value: Mention) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                popup: MenuController::new(),
                list: OptionListState::default(),
                typed: Signal::new(None),
            },
            move |local, context| value.build(local, context),
            |local| local.popup.close(),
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
