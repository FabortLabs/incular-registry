# Citation

A source that an answer is based on.

```sh
cargo incular add toolui/citation
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::toolui::citation::Citation;
use incular::prelude::*;

pub fn preview() -> Widget {
    Citation::new("How tides work", "example.org")
        .snippet("The moon pulls the sea towards it, which makes two high tides a day.")
        .on_open(|| {})
        .into()
}
```

## Examples

### Numbered

```rust
use crate::ui::toolui::citation::Citation;
use incular::prelude::*;

pub fn numbered() -> Widget {
    Citation::new("Tide tables for the North Sea", "tables.example")
        .number(2)
        .on_open(|| {})
        .into()
}
```

## ui/toolui/citation.rs

```rust
//! A source that an answer is based on.

use super::super::{
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Opening the source is up to `on_open`.
#[derive(Clone)]
pub struct Citation {
    source: Rc<Source>,
    on_open: Option<Rc<dyn Fn()>>,
}

#[derive(Clone)]
struct Source {
    title: String,
    site: String,
    snippet: Option<String>,
    number: Option<usize>,
}

impl Citation {
    /// `site` is where it is from, such as `example.org`.
    #[must_use]
    pub fn new(title: impl Into<String>, site: impl Into<String>) -> Self {
        Self {
            source: Rc::new(Source {
                title: title.into(),
                site: site.into(),
                snippet: None,
                number: None,
            }),
            on_open: None,
        }
    }

    /// The sentences that matter.
    #[must_use]
    pub fn snippet(mut self, snippet: impl Into<String>) -> Self {
        Rc::make_mut(&mut self.source).snippet = Some(snippet.into());
        self
    }

    /// The number the text refers to it by.
    #[must_use]
    pub fn number(mut self, number: usize) -> Self {
        Rc::make_mut(&mut self.source).number = Some(number);
        self
    }

    #[must_use]
    pub fn on_open(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_open = Some(Rc::new(callback));
        self
    }
}

fn draw(theme: &Theme, source: &Source, state: Interaction) -> Widget {
    const MARK: f32 = 20.0;
    let mark = source.number.map_or_else(
        || {
            source
                .site
                .chars()
                .take(1)
                .collect::<String>()
                .to_uppercase()
        },
        |number| number.to_string(),
    );
    let mark = Container::new()
        .width(MARK)
        .height(MARK)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(theme.muted)
                .border_radius(BorderRadius::circular(4.0)),
        )
        .child(Text::new(mark).style(Theme::small(theme.foreground)));
    let site = Text::new(source.site.clone())
        .style(Theme::small(theme.muted_foreground))
        .max_lines(Some(1))
        .overflow(TextOverflow::Ellipsis);
    let mut title = Theme::label(theme.card_foreground);
    if state.hovered {
        title = title.decoration(TextDecoration::UNDERLINE);
    }
    let mut lines: Vec<Widget> = vec![
        Row::new([Widget::from(mark), Expanded::new(site).into()])
            .spacing(8.0)
            .into(),
        Text::new(source.title.clone())
            .style(title)
            .max_lines(Some(2))
            .overflow(TextOverflow::Ellipsis)
            .into(),
    ];
    lines.extend(source.snippet.clone().map(|snippet| {
        Text::new(snippet)
            .style(Theme::text(theme.muted_foreground))
            .max_lines(Some(3))
            .overflow(TextOverflow::Ellipsis)
            .into()
    }));
    Container::new()
        .padding(EdgeInsets::all(16.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(
            Column::new(lines)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(6.0),
        )
        .into()
}

impl From<Citation> for Widget {
    fn from(value: Citation) -> Self {
        let Source {
            title,
            site,
            snippet,
            ..
        } = &*value.source;
        let (label, description) = (format!("{title}, {site}"), snippet.clone());
        let source = value.source.clone();
        let mut pressable = Pressable::new(label, move |theme, state| draw(theme, &source, state))
            .semantics(move |semantics| {
                let semantics = semantics.role(SemanticRole::Link);
                match description.clone() {
                    Some(description) => semantics.description(description),
                    None => semantics,
                }
            });
        if let Some(on_open) = value.on_open {
            pressable = pressable.on_press(move || on_open());
        }
        pressable.into()
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
