# Source

A link to where an answer comes from, with a card about it.

```sh
cargo incular add promptkit/source
```

- Works with incular 0.1.6
- Also adds: hover_card, pressable, theme

## Usage

```rust
use crate::ui::promptkit::source::Source;
use incular::prelude::*;

pub fn preview() -> Widget {
    // Hand the address to the system's browser in the callback.
    Source::new(
        "https://doc.rust-lang.org/reference/",
        "The Rust Reference",
        "The main reference for the language, by chapter.",
        |_address| {},
    )
    .into()
}
```

## Examples

### Numbered

With your own label in place of the site.

```rust
use crate::ui::promptkit::source::Source;
use incular::prelude::*;

pub fn numbered() -> Widget {
    Source::new(
        "https://www.example.com/style",
        "A guide to style",
        "How to write code others like to read.",
        |_address| {},
    )
    .label("2")
    .into()
}
```

## ui/promptkit/source.rs

```rust
//! A link to where an answer comes from, with a card about it.

use super::super::{hover_card::HoverCard, pressable::Pressable, theme::Theme};
use incular::prelude::*;
use std::rc::Rc;

/// The card shows while the link is hovered or focused.
#[derive(Clone)]
pub struct Source {
    address: String,
    label: Option<String>,
    title: String,
    description: String,
    on_open: Rc<dyn Fn(&str)>,
}

impl Source {
    /// `on_open` is given the address, to open it in the browser.
    #[must_use]
    pub fn new(
        address: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        on_open: impl Fn(&str) + 'static,
    ) -> Self {
        Self {
            address: address.into(),
            label: None,
            title: title.into(),
            description: description.into(),
            on_open: Rc::new(on_open),
        }
    }

    /// Shows this instead of the site's name, such as a number.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// The site an address is on: `www.example.com/page` is on `example.com`.
#[must_use]
pub fn site(address: &str) -> &str {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    host.strip_prefix("www.").unwrap_or(host)
}

impl From<Source> for Widget {
    fn from(value: Source) -> Self {
        let site = site(&value.address).to_owned();
        let shown = value.label.unwrap_or_else(|| site.clone());
        let name = format!("{}, {site}", value.title);
        let (address, on_open) = (value.address, value.on_open);
        let link = Pressable::new(name, move |theme, state| {
            let (fill, color) = if state.hovered {
                (theme.primary, theme.primary_foreground)
            } else {
                (theme.secondary, theme.muted_foreground)
            };
            Container::new()
                .height(24.0)
                .constraints(Constraints::new(24.0, 180.0, 24.0, 24.0))
                .padding(EdgeInsets::symmetric(8.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(12.0)),
                )
                .child(
                    Row::new([Flexible::new(
                        Text::new(shown.clone())
                            .style(Theme::small(color))
                            .overflow(TextOverflow::Ellipsis)
                            .max_lines(Some(1)),
                    )])
                    .main_axis_alignment(MainAxisAlignment::Center)
                    .main_axis_size(MainAxisSize::Min),
                )
                .into()
        })
        .radius(12.0)
        .semantics(|semantics| semantics.role(SemanticRole::Link))
        .on_press(move || on_open(&address));

        let (title, description) = (value.title, value.description);
        let summary = format!("{title}. {description}");
        HoverCard::new(summary, link, move |context| {
            let theme = Theme::of(context);
            let line = |text: &str, style| Text::new(text).style(style).max_lines(Some(2));
            Column::new([
                line(&site, Theme::small(theme.muted_foreground)),
                line(&title, Theme::label(theme.popover_foreground)),
                line(&description, Theme::text(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0)
            .into()
        })
        .into()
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
