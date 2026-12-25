# Line clamp

Long text that is cut after some lines, with a button to read the rest.

```sh
cargo incular add astryx/line_clamp
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::astryx::line_clamp::LineClamp;
use incular::prelude::*;

pub fn preview() -> Widget {
    let text = "The house stood at the end of the pier for sixty years. Its keeper wrote down \
                every ship that passed, the weather, and what he had for supper. When the light \
                was turned off, the books went to the library in town, where anyone can read \
                them, and where most people only look for their own name.";
    SizedBox::new()
        .width(360.0)
        .child(LineClamp::new(text, 3))
        .into()
}
```

## Examples

### Short text

Without a button, because all of it fits.

```rust
use crate::ui::astryx::line_clamp::LineClamp;
use incular::prelude::*;

pub fn short() -> Widget {
    let text = LineClamp::new("The pier closes at nine.", 3);
    SizedBox::new().width(360.0).child(text).into()
}
```

## ui/astryx/line_clamp.rs

```rust
//! Long text that is cut after some lines, with a button to read the rest.

use super::super::{pressable::Pressable, theme::Theme};
use incular::{
    prelude::*,
    text::{TextPainter, TextSpan},
};

/// The button only shows when there is more to read.
#[derive(Clone, Debug)]
pub struct LineClamp {
    text: String,
    lines: usize,
    style: Option<TextStyle>,
}

impl LineClamp {
    /// Shows this many `lines` at first.
    #[must_use]
    pub fn new(text: impl Into<String>, lines: usize) -> Self {
        Self {
            text: text.into(),
            lines: lines.max(1),
            style: None,
        }
    }

    /// Defaults to that of text.
    #[must_use]
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Whether the text needs more lines than it has.
    fn cut(&self, style: &TextStyle, width: f32) -> bool {
        let height = |lines: Option<usize>| {
            let span = TextSpan::new(self.text.clone()).style(style.clone());
            let mut painter = TextPainter::with_span(span, TextDirection::Ltr);
            painter.set_max_lines(lines).ok()?;
            painter.layout(0.0, width).ok()?;
            painter.height().ok()
        };
        let (some, all) = (height(Some(self.lines)), height(None));
        some.zip(all).is_some_and(|(some, all)| all > some + 1.0)
    }

    fn build(&self, open: &Signal<bool>, theme: &Theme) -> Widget {
        let style = self.style.clone();
        let style = style.unwrap_or_else(|| Theme::text(theme.foreground));
        let (own, open) = (self.clone(), open.clone());
        let (on, signal) = (open.get(), open);
        LayoutBuilder::new(move |_, room| {
            let text = Text::new(own.text.clone()).style(style.clone());
            let text = if on {
                text
            } else {
                text.max_lines(Some(own.lines))
                    .overflow(TextOverflow::Ellipsis)
            };
            if !on && !own.cut(&style, room.max_width()) {
                return text.into();
            }
            let signal = signal.clone();
            let label = if on { "Show less" } else { "Show more" };
            let more = Pressable::new(label, move |theme, state| {
                let color = if state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let text = Text::new(label).style(Theme::label(color));
                Padding::new(EdgeInsets::symmetric(0.0, 4.0), text).into()
            })
            .semantics(move |semantics| semantics.expanded(on))
            .on_press(move || {
                signal.set(!on);
            });
            // It keeps to its lines when the button is pressed.
            Column::new([Widget::from(text), more.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .into()
        })
        .into()
    }
}

impl From<LineClamp> for Widget {
    fn from(value: LineClamp) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |open, context| value.build(open, &Theme::of(context)),
        )
    }
}

// Adapted from Astryx, <https://github.com/meta/astryx>, under the MIT License:
//
// Copyright (c) 2026 Meta Platforms, Inc.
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
