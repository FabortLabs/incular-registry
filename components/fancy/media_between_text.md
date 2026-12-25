# Media between text

A line of text that opens to show a picture between its words.

```sh
cargo incular add fancy/media_between_text
```

- Works with incular 0.1.6
- Also adds: fancy/hovering, letters, motion, theme

## Usage

```rust
use crate::ui::{fancy::media_between_text::MediaBetweenText, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let sky = Container::new()
        .background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, 56.0),
            GradientStops::even(&[hex(0x001d_4ed8), hex(0x00fd_ba74)]),
        ))
        .child(SizedBox::expand());
    MediaBetweenText::new("Evening", sky, "skies").into()
}
```

## ui/fancy/media_between_text.rs

```rust
//! A line of text that opens to show a picture between its words.

use super::{
    super::{letters::spoken, motion::glide, theme::Theme},
    hovering::hovering,
};
use incular::prelude::*;
use std::time::Duration;

/// The pointer opens it. The picture is only there to be looked at.
#[derive(Clone)]
pub struct MediaBetweenText {
    before: String,
    after: String,
    media: Widget,
    size: f32,
    media_size: Size,
}

impl MediaBetweenText {
    /// `media` fills its place, so it should crop itself.
    #[must_use]
    pub fn new(
        before: impl Into<String>,
        media: impl Into<Widget>,
        after: impl Into<String>,
    ) -> Self {
        Self {
            before: before.into(),
            after: after.into(),
            media: media.into(),
            size: 36.0,
            media_size: Size::new(96.0, 56.0),
        }
    }

    /// The font size. Defaults to 36.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The size of the open picture. Defaults to 96 by 56.
    #[must_use]
    pub const fn media_size(mut self, size: Size) -> Self {
        self.media_size = size;
        self
    }

    fn build(&self, theme: &Theme, open: bool) -> Widget {
        let word = |word: &str| -> Widget {
            let style = Theme::title(theme.foreground)
                .font_size(self.size)
                .line_height_absolute(self.size * 1.3);
            Text::new(word).style(style).max_lines(Some(1)).into()
        };
        let (before, after) = (word(&self.before), word(&self.after));
        let (media, room) = (self.media.clone(), self.media_size);
        let goal = if open { 1.0 } else { 0.0 };
        let row = glide(goal, goal, Duration::from_millis(350), move |part: f32| {
            // It is uncovered from the middle, and keeps its own size.
            let media = SizedBox::new()
                .width(room.width)
                .height(room.height)
                .child(media.clone());
            let media = Center::new(media).width_factor(part);
            let media = ClipRRect::new(BorderRadius::circular(8.0), media);
            Row::new([
                before.clone(),
                SizedBox::new().height(room.height).child(media).into(),
                after.clone(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(part.mul_add(4.0, 8.0))
            .into()
        });
        spoken(format!("{} {}", self.before, self.after), row)
    }
}

impl From<MediaBetweenText> for Widget {
    fn from(value: MediaBetweenText) -> Self {
        Builder::new(move |context| {
            let (own, theme) = (value.clone(), Theme::of(context));
            hovering(move |changes| own.build(&theme, !changes.is_multiple_of(2)))
        })
        .into()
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
