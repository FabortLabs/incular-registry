# Prompt suggestion

A question to start with, or one that completes what the user types.

```sh
cargo incular add promptkit/prompt_suggestion
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::promptkit::prompt_suggestion::PromptSuggestion;
use incular::prelude::*;

pub fn preview() -> Widget {
    let start =
        ["Tell me a joke", "What is new?"].map(|text| PromptSuggestion::new(text, |_prompt| {}));
    Wrap::new(start).spacing(8.0).run_spacing(8.0).into()
}
```

## Examples

### Completing

With what has been typed so far marked.

```rust
use crate::ui::promptkit::prompt_suggestion::PromptSuggestion;
use incular::prelude::*;

pub fn completing() -> Widget {
    let complete = [
        "Plan a trip to the coast",
        "Plan a dinner for six",
        "Make a meal plan",
    ]
    .map(|text| PromptSuggestion::new(text, |_prompt| {}).completing("plan"));
    let list = Column::new(complete)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
    SizedBox::new().width(340.0).child(list).into()
}
```

## ui/promptkit/prompt_suggestion.rs

```rust
//! A question to start with, or one that completes what the user types.

use super::super::{pressable::Pressable, theme::Theme};
use incular::{
    prelude::*,
    text::{RichText, TextSpan},
};
use std::{ops::Range, rc::Rc};

#[derive(Clone)]
pub struct PromptSuggestion {
    text: String,
    typed: Option<String>,
    on_press: Rc<dyn Fn(&str)>,
}

impl PromptSuggestion {
    /// `on_press` is given the text.
    #[must_use]
    pub fn new(text: impl Into<String>, on_press: impl Fn(&str) + 'static) -> Self {
        Self {
            text: text.into(),
            typed: None,
            on_press: Rc::new(on_press),
        }
    }

    /// Shows a row for a list instead of a pill, with `typed` standing out.
    #[must_use]
    pub fn completing(mut self, typed: impl Into<String>) -> Self {
        self.typed = Some(typed.into());
        self
    }
}

/// Where `part` is in `text`, whatever its case.
#[must_use]
pub fn find(text: &str, part: &str) -> Option<Range<usize>> {
    let part = part.trim();
    if part.is_empty() {
        return None;
    }
    let same = |found: &str| {
        let mut letters = found.chars().flat_map(char::to_lowercase);
        let mut wanted = part.chars().flat_map(char::to_lowercase);
        loop {
            match (letters.next(), wanted.next()) {
                (_, None) => return true,
                (one, other) if one == other => {}
                _ => return false,
            }
        }
    };
    let (start, _) = text
        .char_indices()
        .find(|(start, _)| same(&text[*start..]))?;
    let rest = &text[start..];
    let length = rest
        .char_indices()
        .nth(part.chars().count())
        .map_or(rest.len(), |(end, _)| end);
    Some(start..start + length)
}

fn completion(theme: &Theme, text: &str, typed: &str) -> RichText {
    let quiet = Theme::text(theme.muted_foreground);
    let found = find(text, typed).unwrap_or(0..0);
    let span = |part: &str, style: TextStyle| TextSpan::new(part).style(style);
    RichText::new(TextSpan::empty().style(quiet.clone()).children([
        span(&text[..found.start], quiet.clone()),
        span(&text[found.clone()], Theme::label(theme.foreground)),
        span(&text[found.end..], quiet),
    ]))
}

impl From<PromptSuggestion> for Widget {
    fn from(value: PromptSuggestion) -> Self {
        let (text, typed) = (value.text.clone(), value.typed);
        let list = typed.is_some();
        let (given, on_press) = (value.text.clone(), value.on_press);
        let button = Pressable::new(value.text, move |theme, state| {
            let fill = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let content: Self = typed.as_ref().map_or_else(
                || {
                    let style = Theme::label(theme.foreground);
                    Text::new(text.clone()).style(style).into()
                },
                |typed| completion(theme, &text, typed).into(),
            );
            let (line, radius) = if list {
                (Color::TRANSPARENT, theme.radius)
            } else {
                (theme.input, 20.0)
            };
            Container::new()
                .padding(EdgeInsets::symmetric(if list { 12.0 } else { 18.0 }, 9.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, line))
                        .border_radius(BorderRadius::circular(radius)),
                )
                .child(content)
                .into()
        })
        .on_press(move || on_press(&given));
        if list { button } else { button.radius(20.0) }.into()
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
