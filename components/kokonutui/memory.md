# Memory

What an assistant remembers about someone, who can change and forget it.

```sh
cargo incular add kokonutui/memory
```

- Works with incular 0.1.6
- Also adds: button, icon, input, marks, theme

## Usage

```rust
use crate::ui::kokonutui::memory::{Fact, MemoryList};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            Signal::new(vec![
                Fact::new("About you", "Lives in Lisbon"),
                Fact::new("Food", "Does not eat meat"),
                Fact::new("Food", "Likes it very spicy"),
                Fact::new("Work", "Wants short answers"),
            ])
        },
        |facts, _| {
            SizedBox::new()
                .width(360.0)
                .child(MemoryList::new(facts.clone()))
                .into()
        },
    )
}
```

## ui/kokonutui/memory.rs

```rust
//! What an assistant remembers about someone, who can change and forget it.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    marks::{Mark, mark},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::rc::Rc;

/// Something it remembers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fact {
    /// What it is about, such as "Food".
    pub topic: String,
    pub text: String,
}

impl Fact {
    #[must_use]
    pub fn new(topic: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            topic: topic.into(),
            text: text.into(),
        }
    }
}

/// The last fact that was forgotten can be brought back.
#[derive(Clone)]
pub struct MemoryList {
    facts: Signal<Vec<Fact>>,
}

struct Local {
    /// The fact being changed.
    edited: Signal<Option<usize>>,
    text: TextEditingController,
    /// The last one that is gone, and where it was.
    gone: Signal<Option<(usize, Fact)>>,
}

impl MemoryList {
    #[must_use]
    pub const fn new(facts: Signal<Vec<Fact>>) -> Self {
        Self { facts }
    }

    fn tool(
        label: String,
        sign: impl Fn(Color) -> Widget + 'static,
        press: impl Fn() + 'static,
    ) -> Widget {
        Button::icon(label, sign)
            .variant(ButtonVariant::Ghost)
            .on_press(press)
            .into()
    }

    fn row(&self, local: &Rc<Local>, index: usize, fact: &Fact, theme: &Theme) -> Widget {
        if local.edited.get() == Some(index) {
            let (own, value) = (local.clone(), self.clone());
            let save = Rc::new(move || {
                let text = own.text.text().trim().to_owned();
                if !text.is_empty() {
                    value.facts.update(|facts| {
                        if let Some(fact) = facts.get_mut(index) {
                            fact.text = text;
                        }
                    });
                }
                own.edited.set(None);
            });
            let enter = save.clone();
            let input = Input::new(format!("Change {}", fact.text), local.text.clone())
                .on_submit(move |_| enter());
            let save = Button::new("Save")
                .size(ButtonSize::Small)
                .on_press(move || save());
            return Row::new([Expanded::new(input).into(), Widget::from(save)])
                .spacing(8.0)
                .into();
        }
        let (own, text, value) = (local.clone(), fact.text.clone(), self.clone());
        let change = Self::tool(
            format!("Change {}", fact.text),
            |color| mark(Mark::Pencil, 16.0, color),
            move || {
                own.text.set_text(text.clone());
                own.edited.set(Some(index));
            },
        );
        let own = local.clone();
        let forget = Self::tool(
            format!("Forget {}", fact.text),
            |color| icon(Glyph::Close, 16.0, color),
            move || {
                value.facts.update(|facts| {
                    if index < facts.len() {
                        own.gone.set(Some((index, facts.remove(index))));
                    }
                });
                own.edited.set(None);
            },
        );
        let text = Text::new(fact.text.clone()).style(Theme::text(theme.foreground));
        Row::new([Expanded::new(text).into(), change, forget]).into()
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let facts = self.facts.get();
        let mut topics: Vec<&str> = Vec::new();
        for fact in &facts {
            if !topics.contains(&fact.topic.as_str()) {
                topics.push(&fact.topic);
            }
        }
        let groups = topics.into_iter().map(|topic| {
            let head = Text::new(topic).style(Theme::small(theme.muted_foreground));
            let own = facts.iter().enumerate();
            let own = own.filter(|(_, fact)| fact.topic == topic);
            let rows = own.map(|(index, fact)| self.row(local, index, fact, theme));
            let group = Column::new(std::iter::once(head.into()).chain(rows))
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(2.0);
            KeyedSubtree::new(ValueKey::new(topic.to_owned()), group).into()
        });
        let mut groups: Vec<Widget> = groups.collect();
        if groups.is_empty() {
            let none = Text::new("Nothing is remembered.");
            groups.push(none.style(Theme::text(theme.muted_foreground)).into());
        }
        if let Some((index, fact)) = local.gone.get() {
            let said = Text::new(format!("Forgot \u{201c}{}\u{201d}", fact.text))
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let said = Semantics::new(said).live_region(true);
            let (value, own) = (self.facts.clone(), local.clone());
            let undo = Button::new("Undo")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || {
                    value.update(|facts| facts.insert(index.min(facts.len()), fact.clone()));
                    own.gone.set(None);
                });
            let row = Row::new([Expanded::new(said).into(), Widget::from(undo)]);
            groups.push(row.spacing(8.0).into());
        }
        Column::new(groups)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(14.0)
            .into()
    }
}

impl From<MemoryList> for Widget {
    fn from(value: MemoryList) -> Self {
        let local = || {
            Rc::new(Local {
                edited: Signal::new(None),
                text: TextEditingController::new(),
                gone: Signal::new(None),
            })
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
