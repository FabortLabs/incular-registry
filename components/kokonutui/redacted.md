# Redacted

Text where private parts are covered, each until it is pressed.

```sh
cargo incular add kokonutui/redacted
```

- Works with incular 0.1.6
- Also adds: letters, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::redacted::{Part, Redacted};
use incular::prelude::*;

pub fn preview() -> Widget {
    let text = Redacted::new([
        Part::plain("Please send the parcel to"),
        Part::secret("name", "Noor Verhage"),
        Part::plain("at"),
        Part::secret("address", "8 Canal Street"),
        Part::plain("and write to"),
        Part::secret("email", "noor@example.com"),
        Part::plain("once it is on its way."),
    ]);
    SizedBox::new().width(360.0).child(text).into()
}
```

## ui/kokonutui/redacted.rs

```rust
//! Text where private parts are covered, each until it is pressed.

use super::super::{letters::position, pressable::Pressable, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{collections::BTreeSet, rc::Rc};

/// A part of the text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Part {
    Plain(String),
    /// What kind of secret it is, such as "email", and the secret.
    Secret(String, String),
}

impl Part {
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self::Plain(text.into())
    }

    #[must_use]
    pub fn secret(kind: impl Into<String>, text: impl Into<String>) -> Self {
        Self::Secret(kind.into(), text.into())
    }
}

/// A covered part is not read by assistive technology either, only its kind.
#[derive(Clone, Debug)]
pub struct Redacted {
    parts: Rc<[Part]>,
}

impl Redacted {
    #[must_use]
    pub fn new(parts: impl IntoIterator<Item = Part>) -> Self {
        Self {
            parts: parts.into_iter().collect(),
        }
    }

    fn secret(index: usize, kind: &str, text: &str, shown: &Signal<BTreeSet<usize>>) -> Widget {
        let open = shown.get().contains(&index);
        let label = if open {
            format!("{text}, {kind}, cover it")
        } else {
            format!("Covered {kind}, show it")
        };
        let (kind, text, shown) = (kind.to_owned(), text.to_owned(), shown.clone());
        Pressable::new(label, move |theme, state| {
            let (words, fill, color) = if open {
                (&text, theme.accent, theme.accent_foreground)
            } else {
                (&kind, theme.foreground, theme.background)
            };
            let light = if state.hovered { 0.85 } else { 1.0 };
            let words = Text::new(words.clone()).style(Theme::text(color));
            let words = Container::new()
                .padding(EdgeInsets::symmetric(6.0, 2.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(4.0)),
                )
                .child(ExcludeSemantics::new(words));
            Opacity::new(light, words).into()
        })
        .radius(4.0)
        .on_press(move || {
            shown.update(|shown| {
                if !shown.remove(&index) {
                    shown.insert(index);
                }
            });
        })
        .into()
    }

    fn build(&self, shown: &Signal<BTreeSet<usize>>, theme: &Theme) -> Widget {
        let parts = self.parts.iter().enumerate();
        // Each word of the plain parts can go to the next line.
        let parts = parts.flat_map(|(index, part)| match part {
            Part::Plain(text) => {
                let words = text.split_whitespace();
                let words = words.map(|word| Text::new(word).style(Theme::text(theme.foreground)));
                words.map(Widget::from).collect()
            }
            Part::Secret(kind, text) => vec![Self::secret(index, kind, text, shown)],
        });
        let hidden = self.parts.iter().enumerate().filter(|(index, part)| {
            matches!(part, Part::Secret(..)) && !shown.get().contains(index)
        });
        let hidden = position(hidden.count());
        let text = Wrap::new(parts)
            .spacing(4.0)
            .run_spacing(4.0)
            .cross_axis_alignment(WrapCrossAlignment::Center);
        let said =
            Text::new(format!("{hidden} covered")).style(Theme::small(theme.muted_foreground));
        Column::new([Widget::from(text), said.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(10.0)
            .into()
    }
}

impl From<Redacted> for Widget {
    fn from(value: Redacted) -> Self {
        Self::with_mounted_value(
            || Signal::new(BTreeSet::new()),
            move |shown, context| value.build(shown, &Theme::of(context)),
        )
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
