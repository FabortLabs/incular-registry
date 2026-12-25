# Prompt library

Texts to search through and copy.

```sh
cargo incular add cult/prompt_library
```

- Works with incular 0.1.6
- Also adds: button, clipboard, empty, icon, input, theme

## Usage

```rust
use crate::ui::cult::prompt_library::{Prompt, PromptLibrary};
use incular::prelude::*;

pub fn preview() -> Widget {
    let prompts = [
        Prompt::new(
            "Shorter",
            "Writing",
            "Say the same in half as many words, and keep every number.",
        ),
        Prompt::new(
            "Find the bug",
            "Code",
            "Read this function line by line and say which input breaks it.",
        ),
        Prompt::new(
            "Reply kindly",
            "Writing",
            "Answer this letter with a no that leaves the door open.",
        ),
    ];
    let library = PromptLibrary::new(prompts);
    SizedBox::new().width(400.0).child(library).into()
}
```

## ui/cult/prompt_library.rs

```rust
//! Texts to search through and copy.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    clipboard::Clipboard,
    empty::Empty,
    icon::{Glyph, icon},
    input::Input,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// A text of a [`PromptLibrary`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    title: String,
    text: String,
    group: String,
}

impl Prompt {
    /// `group` says what it is for, such as `Writing`.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        group: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            group: group.into(),
        }
    }

    fn has(&self, words: &str) -> bool {
        let words = words.trim().to_lowercase();
        let texts = [&self.title, &self.text, &self.group];
        texts
            .into_iter()
            .any(|text| text.to_lowercase().contains(&words))
    }
}

type OnUse = Rc<dyn Fn(&str)>;

/// As wide as its parent, which must bound it.
#[derive(Clone)]
pub struct PromptLibrary {
    prompts: Rc<[Prompt]>,
    on_use: Option<OnUse>,
}

#[derive(Clone)]
struct Local {
    field: TextEditingController,
    words: Signal<String>,
    group: Signal<Option<String>>,
    copied: Signal<Option<String>>,
}

impl PromptLibrary {
    #[must_use]
    pub fn new(prompts: impl IntoIterator<Item = Prompt>) -> Self {
        Self {
            prompts: prompts.into_iter().collect(),
            on_use: None,
        }
    }

    /// Adds a button to each text, which hands it to you.
    #[must_use]
    pub fn on_use(mut self, callback: impl Fn(&str) + 'static) -> Self {
        self.on_use = Some(Rc::new(callback));
        self
    }

    fn groups(&self, local: &Local) -> Widget {
        let mut names: Vec<&String> = Vec::new();
        for prompt in &*self.prompts {
            if !names.contains(&&prompt.group) {
                names.push(&prompt.group);
            }
        }
        let chosen = local.group.get();
        let names = names.into_iter().cloned().map(Some);
        let buttons = std::iter::once(None).chain(names).map(|group| {
            let choose = local.group.clone();
            let variant = if group == chosen {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            };
            let is_chosen = group == chosen;
            let name = group.clone().unwrap_or_else(|| "All".into());
            Button::new(name)
                .size(ButtonSize::Small)
                .variant(variant)
                .on_press(move || {
                    choose.set(group.clone());
                })
                .into_pressable()
                .semantics(move |semantics| semantics.selected(is_chosen))
        });
        Wrap::new(buttons).spacing(4.0).run_spacing(4.0).into()
    }

    fn card(&self, prompt: &Prompt, local: &Local, theme: &Theme, clipboard: &Clipboard) -> Widget {
        let texts = Column::new([
            Text::new(prompt.title.clone()).style(Theme::label(theme.card_foreground)),
            Text::new(prompt.text.clone())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(2))
                .overflow(TextOverflow::Ellipsis),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0);
        let copied = local.copied.get().as_ref() == Some(&prompt.title);
        let (done, clipboard, own) = (local.copied.clone(), clipboard.clone(), prompt.clone());
        let mut copy = Button::new(if copied { "Copied" } else { "Copy" });
        if copied {
            copy = copy.leading(|color| icon(Glyph::Check, 14.0, color));
        }
        let copy = copy
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                if clipboard.write(&own.text) {
                    done.set(Some(own.title.clone()));
                }
            });
        let mut buttons = vec![copy];
        buttons.extend(self.on_use.clone().map(|on_use| {
            let text = prompt.text.clone();
            Button::new("Use")
                .size(ButtonSize::Small)
                .on_press(move || on_use(&text))
        }));
        let buttons = Row::new(buttons)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let row = Row::new([Widget::from(Expanded::new(texts)), buttons.into()]).spacing(12.0);
        let card = Container::new()
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(row);
        // The buttons have the same names in every card.
        Semantics::new(card)
            .role(SemanticRole::Group)
            .label(prompt.title.clone())
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme, clipboard: &Clipboard) -> Widget {
        let (words, group) = (local.words.get(), local.group.get());
        let typed = local.words.clone();
        let search = Input::new("Search prompts", local.field.clone())
            .placeholder("Search…")
            .on_change(move |text| {
                typed.set(text);
            });
        let mut parts = vec![search.into(), self.groups(local)];
        let found = self.prompts.iter().filter(|prompt| {
            prompt.has(&words) && group.as_ref().is_none_or(|group| *group == prompt.group)
        });
        let cards: Vec<Widget> = found
            .map(|prompt| self.card(prompt, local, theme, clipboard))
            .collect();
        if cards.is_empty() {
            parts.push(Empty::new("Nothing found").into());
        }
        parts.extend(cards);
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .into()
    }
}

impl From<PromptLibrary> for Widget {
    fn from(value: PromptLibrary) -> Self {
        let local = || Local {
            field: TextEditingController::new(),
            words: Signal::new(String::new()),
            group: Signal::new(None),
            copied: Signal::new(None),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context), &Clipboard::of(context))
        })
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
