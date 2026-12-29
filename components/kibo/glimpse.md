# Glimpse

A link that shows a picture of its page while it is hovered.

```sh
cargo incular add kibo/glimpse
```

- Works with incular 0.1.6
- Also adds: drawing, hover_card, pressable, theme

## Usage

```rust
use crate::ui::{kibo::glimpse::Glimpse, theme::{Theme, hex}};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = LinearGradient::new(
        Offset::ZERO,
        Offset::new(240.0, 130.0),
        GradientStops::even(&[hex(0xea_58_0c), hex(0x78_35_0f)]),
    );
    let link = Glimpse::new(
        "Rust",
        "Rust programming language",
        "A language to build reliable and efficient software.",
    )
    .picture(Container::new().background(picture))
    .on_press(|| {});
    Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        Row::new([
            Widget::from(Text::new("It is written in").style(style.clone())),
            link.clone().into(),
            Text::new("from end to end.").style(style).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0)
        .into()
    })
    .into()
}
```

## ui/kibo/glimpse.rs

```rust
//! A link that shows a picture of its page while it is hovered.

use super::super::{drawing::over, hover_card::HoverCard, pressable::Pressable, theme::Theme};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct Glimpse {
    link: String,
    title: String,
    description: String,
    picture: Option<Widget>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Glimpse {
    /// `link` is the text of the link; the others say what is behind it.
    #[must_use]
    pub fn new(
        link: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            link: link.into(),
            title: title.into(),
            description: description.into(),
            picture: None,
            on_press: None,
        }
    }

    /// The picture of the page.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    /// Opens the page.
    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    fn card(&self, theme: &Theme) -> Widget {
        let picture = self.picture.clone().map(|picture| {
            let radius = BorderRadius::circular(theme.radius - 2.0);
            let picture = AspectRatio::new(1.9, picture);
            Padding::new(
                EdgeInsets::only(0.0, 0.0, 0.0, 8.0),
                ClipRRect::new(radius, picture),
            )
            .into()
        });
        let title = Text::new(self.title.clone())
            .style(Theme::label(theme.popover_foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let description = Text::new(self.description.clone())
            .style(Theme::small(theme.muted_foreground))
            .max_lines(Some(2))
            .overflow(TextOverflow::Ellipsis);
        let parts = picture
            .into_iter()
            .chain([title.into(), description.into()]);
        Column::new(parts.collect::<Vec<Widget>>())
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(2.0)
            .into()
    }
}

impl From<Glimpse> for Widget {
    fn from(value: Glimpse) -> Self {
        let text = value.link.clone();
        let mut link = Pressable::new(text.clone(), move |theme, state| {
            let line = if state.hovered {
                theme.foreground
            } else {
                theme.border
            };
            let text = Text::new(text.clone()).style(Theme::label(theme.foreground));
            over(text, line, |line, canvas, size| {
                let under = Offset::new(0.0, size.height - 1.0);
                let under = Rect::from_origin_size(under, Size::new(size.width, 1.0));
                canvas.draw_rect(under, &Paint::new().color(*line));
            })
        })
        .semantics(|semantics| semantics.role(SemanticRole::Link));
        if let Some(on_press) = value.on_press.clone() {
            link = link.on_press(move || on_press());
        }
        let summary = format!("{}. {}", value.title, value.description);
        HoverCard::new(summary, link, move |context| {
            value.card(&Theme::of(context))
        })
        .into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
