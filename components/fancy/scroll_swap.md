# Scroll swap

Text that rolls over to a copy of itself as you scroll.

```sh
cargo incular add fancy/scroll_swap
```

- Works with incular 0.1.6
- Also adds: letters, theme

## Usage

```rust
use crate::ui::{
    fancy::scroll_swap::ScrollSwap, scroll_area::ScrollArea, theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(ScrollController::new, |scroll, context| {
        let theme = Theme::of(context);
        let words = [
            ("Scroll", 0x00f4_3f5e),
            ("and the", 0x00f9_7316),
            ("words", 0x0022_c55e),
            ("roll over", 0x003b_82f6),
        ];
        let words = words.into_iter().zip([0.0, 50.0, 100.0, 150.0]);
        let words = words.map(|((word, color), from)| {
            ScrollSwap::new(word, scroll.clone(), from, from + 70.0).next(hex(color))
        });
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0);
        let hint = Text::new("Scroll down").style(Theme::small(theme.muted_foreground));
        let content = Column::new([Widget::from(hint), words.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(100.0);
        let content = Padding::new(EdgeInsets::only(24.0, 24.0, 24.0, 90.0), content);
        SizedBox::new()
            .width(360.0)
            .height(260.0)
            .child(ScrollArea::new(content).controller(scroll.clone()))
            .into()
    })
}
```

## ui/fancy/scroll_swap.rs

```rust
//! Text that rolls over to a copy of itself as you scroll.

use super::super::{letters::spoken, theme::Theme};
use incular::{config::Clip, prelude::*};

#[derive(Clone)]
pub struct ScrollSwap {
    text: String,
    scroll: ScrollController,
    from: f32,
    to: f32,
    size: f32,
    next: Option<Color>,
}

impl ScrollSwap {
    /// It rolls while the offset of `scroll` goes `from` one place `to`
    /// another.
    #[must_use]
    pub fn new(text: impl Into<String>, scroll: ScrollController, from: f32, to: f32) -> Self {
        Self {
            text: text.into(),
            scroll,
            from,
            to,
            size: 40.0,
            next: None,
        }
    }

    /// The font size. Defaults to 40.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The color of the copy. Defaults to that of the text.
    #[must_use]
    pub const fn next(mut self, color: Color) -> Self {
        self.next = Some(color);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let way = self.to - self.from;
        let part = if way.abs() > f32::EPSILON {
            ((self.scroll.offset() - self.from) / way).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let copy = |place: f32, color: Color| {
            let style = TextStyle::new()
                .font_size(self.size)
                .line_height_absolute(self.size * 1.25)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(color);
            let text = Text::new(self.text.clone()).style(style).max_lines(Some(1));
            FractionalTranslation::new(Offset::new(0.0, place), text)
        };
        let next = self.next.unwrap_or(theme.foreground);
        let copies = Stack::new([copy(-part, theme.foreground), copy(1.0 - part, next)]);
        let copies = ClipRect::new(copies.clip_behavior(Clip::None));
        spoken(self.text.clone(), copies)
    }
}

impl From<ScrollSwap> for Widget {
    fn from(value: ScrollSwap) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
