# Link preview

A picture, a title and a few words about a page.

```sh
cargo incular add toolui/link_preview
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::{theme::hex, toolui::link_preview::LinkPreview};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(360.0, 140.0),
        GradientStops::even(&[hex(0x38_64_b4), hex(0xf0_aa_78)]),
    );
    let card = LinkPreview::new("A week on the coast", "travel.example", || {})
        .description("Seven walks between lighthouses, with trains back.")
        .picture(Container::new().background(sky));
    SizedBox::new().width(360.0).child(card).into()
}
```

## ui/toolui/link_preview.rs

```rust
//! A picture, a title and a few words about a page.

use super::super::{
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Your app fetches the page and its picture. Opening it is up to `on_open`.
#[derive(Clone)]
pub struct LinkPreview {
    title: String,
    site: String,
    description: Option<String>,
    picture: Option<Widget>,
    on_open: Rc<dyn Fn()>,
}

impl LinkPreview {
    /// `site` is where the page is, such as `example.org`.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        site: impl Into<String>,
        on_open: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            site: site.into(),
            description: None,
            picture: None,
            on_open: Rc::new(on_open),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Fills the top, 140 high.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    fn draw(&self, theme: &Theme, state: Interaction) -> Widget {
        const PICTURE: f32 = 140.0;
        let line = |text: &str, style: TextStyle, lines: usize| {
            Text::new(text)
                .style(style)
                .max_lines(Some(lines))
                .overflow(TextOverflow::Ellipsis)
                .into()
        };
        let mut title = Theme::title(theme.card_foreground);
        if state.hovered {
            title = title.decoration(TextDecoration::UNDERLINE);
        }
        let mut lines: Vec<Widget> = vec![
            line(&self.site, Theme::small(theme.muted_foreground), 1),
            line(&self.title, title, 2),
        ];
        lines.extend(
            self.description
                .as_deref()
                .map(|text| line(text, Theme::text(theme.muted_foreground), 2)),
        );
        let text = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0);
        let picture = self
            .picture
            .clone()
            .map(|picture| SizedBox::new().height(PICTURE).child(picture).into());
        let parts = picture
            .into_iter()
            .chain([Padding::new(EdgeInsets::all(16.0), text).into()]);
        let content = Column::new(parts.collect::<Vec<Widget>>())
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let radius = theme.radius * 1.5;
        let outline = BoxDecoration::new()
            .border(Border::new(1.0, theme.border))
            .border_radius(BorderRadius::circular(radius));
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border_radius(BorderRadius::circular(radius)),
            )
            .foreground_decoration(outline)
            .child(ClipRRect::new(radius, content))
            .into()
    }
}

impl From<LinkPreview> for Widget {
    fn from(value: LinkPreview) -> Self {
        let label = format!("{}, {}", value.title, value.site);
        let (description, on_open) = (value.description.clone(), value.on_open.clone());
        Pressable::new(label, move |theme, state| value.draw(theme, state))
            .radius(12.0)
            .semantics(move |semantics| {
                let semantics = semantics.role(SemanticRole::Link);
                match description.clone() {
                    Some(description) => semantics.description(description),
                    None => semantics,
                }
            })
            .on_press(move || on_open())
            .into()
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
