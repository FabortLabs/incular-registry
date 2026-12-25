# Image card

A picture with its caption, in an outline with a hard shadow.

```sh
cargo incular add neobrutalism/image_card
```

- Works with incular 0.1.6
- Also adds: neobrutalism/brutal, theme

## Usage

```rust
use crate::ui::neobrutalism::image_card::ImageCard;
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let dusk = LinearGradient::new(
        Offset::ZERO,
        Offset::new(120.0, 180.0),
        GradientStops::even(&[
            Color::rgba(250, 204, 21, 255),
            Color::rgba(244, 63, 94, 255),
        ]),
    );
    let picture = Container::new().background(dusk);
    ImageCard::new(picture, "Dusk, seen from the roof", Size::new(240.0, 180.0)).into()
}
```

## ui/neobrutalism/image_card.rs

```rust
//! A picture with its caption, in an outline with a hard shadow.

use super::{
    super::theme::Theme,
    brutal::{Brutal, SHADOW},
};
use incular::prelude::*;

#[derive(Clone)]
pub struct ImageCard {
    picture: Widget,
    caption: String,
    size: Size,
}

impl ImageCard {
    /// `picture` fills `size`, above the `caption`.
    #[must_use]
    pub fn new(picture: impl Into<Widget>, caption: impl Into<String>, size: Size) -> Self {
        Self {
            picture: picture.into(),
            caption: caption.into(),
            size,
        }
    }
}

impl From<ImageCard> for Widget {
    fn from(value: ImageCard) -> Self {
        Builder::new(move |context| {
            let brutal = Brutal::of(&Theme::of(context));
            let line = Container::new().height(2.0).color(brutal.outline);
            let caption = Text::new(value.caption.clone())
                .style(Theme::label(brutal.main_foreground))
                .max_lines(Some(2));
            let picture = SizedBox::new()
                .height(value.size.height)
                .child(value.picture.clone());
            let all = Column::new([
                Self::from(picture),
                line.into(),
                Padding::new(EdgeInsets::all(14.0), caption).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
            Container::new()
                .width(value.size.width)
                .padding(EdgeInsets::all(2.0))
                .decoration(brutal.decoration(brutal.main, SHADOW))
                .child(ClipRRect::new(BorderRadius::circular(3.0), all))
                .into()
        })
        .into()
    }
}

// Adapted from Neobrutalism components, <https://github.com/ekmas/neobrutalism-components>, under the MIT License:
//
// Copyright (c) 2023 Samuel Breznjak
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
