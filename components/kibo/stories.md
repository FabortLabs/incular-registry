# Stories

Stories of people in a row, which open to be watched one by one.

```sh
cargo incular add kibo/stories
```

- Works with incular 0.1.6
- Also adds: avatar, drawing, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::{
    kibo::stories::{Stories, Story},
    theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let people = [
        ("Ada", 0xf4_3f_5e, 0xf5_9e_0b),
        ("Grace", 0x06_b6_d4, 0x3b_82_f6),
        ("Alan", 0x22_c5_5e, 0x0f_76_6e),
        ("Radia", 0xa8_55_f7, 0xec_48_99),
        ("Edsger", 0x64_74_8b, 0x0f_17_2a),
    ];
    let stories = people.map(|(name, from, to)| {
        let picture = LinearGradient::new(
            Offset::ZERO,
            Offset::new(120.0, 180.0),
            GradientStops::even(&[hex(from), hex(to)]),
        );
        Story::new(name, Container::new().background(picture)).on_open(|| {})
    });
    Stories::new("Stories", stories).into()
}
```

## ui/kibo/stories.rs

```rust
//! Stories of people in a row, which open to be watched one by one.

use super::super::{
    avatar::Avatar, drawing::readable, pressable::Pressable, scroll_area::ScrollArea, theme::Theme,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::rc::Rc;

/// The start of someone's story.
#[derive(Clone)]
pub struct Story {
    author: String,
    picture: Widget,
    on_open: Option<Rc<dyn Fn()>>,
}

impl Story {
    /// `picture` fills the card.
    #[must_use]
    pub fn new(author: impl Into<String>, picture: impl Into<Widget>) -> Self {
        Self {
            author: author.into(),
            picture: picture.into(),
            on_open: None,
        }
    }

    /// Opens the story: in a `Reel`, for example.
    #[must_use]
    pub fn on_open(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_open = Some(Rc::new(callback));
        self
    }

    fn card(self, size: Size) -> Widget {
        let (author, picture) = (self.author.clone(), self.picture);
        let mut card = Pressable::new(format!("Story of {}", self.author), move |theme, state| {
            // The name is over a shade, as the picture can have any colour.
            let shade = LinearGradient::new(
                Offset::new(0.0, size.height * 0.5),
                Offset::new(0.0, size.height),
                GradientStops::even(&[Color::TRANSPARENT, Color::rgba(0, 0, 0, 170)]),
            );
            let name = Text::new(author.clone())
                .style(Theme::small(readable(Color::BLACK)).font_weight(FontWeight::MEDIUM))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let who = Row::new([
                Widget::from(Avatar::new(author.clone()).size(24.0)),
                Expanded::new(name).into(),
            ])
            .spacing(8.0);
            let grown = if state.hovered { 1.04 } else { 1.0 };
            let layers = Stack::new([
                Positioned::fill(Transform::scale(grown, picture.clone())),
                Positioned::fill(Container::new().background(shade)),
                Positioned::new(who).left(8.0).right(8.0).bottom(8.0),
            ]);
            let radius = BorderRadius::circular(theme.radius + 2.0);
            SizedBox::new()
                .width(size.width)
                .height(size.height)
                .child(ClipRRect::new(radius, layers))
                .into()
        })
        .radius(12.0);
        if let Some(on_open) = self.on_open {
            card = card.on_press(move || on_open());
        }
        card.into()
    }
}

#[derive(Clone)]
pub struct Stories {
    label: String,
    stories: Vec<Story>,
    size: Size,
}

impl Stories {
    #[must_use]
    pub fn new(label: impl Into<String>, stories: impl IntoIterator<Item = Story>) -> Self {
        Self {
            label: label.into(),
            stories: stories.into_iter().collect(),
            size: Size::new(120.0, 180.0),
        }
    }

    /// The size of each card.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }
}

impl From<Stories> for Widget {
    fn from(value: Stories) -> Self {
        let cards = value
            .stories
            .into_iter()
            .map(|story| story.card(value.size));
        let cards = Row::new(cards.collect::<Vec<Self>>())
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
        // There is room for the focus ring, and below for the scrollbar.
        let cards = Padding::new(EdgeInsets::only(4.0, 4.0, 4.0, 12.0), cards);
        Semantics::new(ScrollArea::new(cards).horizontal())
            .role(SemanticRole::Group)
            .label(value.label)
            .container(true)
            .explicit_child_nodes(true)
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
