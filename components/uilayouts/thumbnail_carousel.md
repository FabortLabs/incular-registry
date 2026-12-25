# Thumbnail carousel

One large picture, and small ones of all under or beside it.

```sh
cargo incular add uilayouts/thumbnail_carousel
```

- Works with incular 0.1.6
- Also adds: carousel, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::{theme::hex, uilayouts::thumbnail_carousel::{Shot, ThumbnailCarousel}};
use incular::prelude::*;

fn sample() -> ThumbnailCarousel {
    // Your pictures go here.
    let shot = |label: &str, from, to| {
        let light = GradientStops::even(&[hex(from), hex(to)]);
        let light = LinearGradient::new(Offset::ZERO, Offset::new(300.0, 200.0), light);
        Shot::new(label, Container::new().background(light))
    };
    ThumbnailCarousel::new(
        "The house",
        Signal::new(0),
        [
            shot("The front", 0x0e_74_90, 0x6e_e7_b7),
            shot("The kitchen", 0xb4_53_09, 0xfd_e0_47),
            shot("The garden", 0x14_53_2d, 0xbe_f2_65),
            shot("The stairs", 0x31_2e_81, 0xf4_72_b6),
        ],
    )
    .height(200.0)
}

pub fn preview() -> Widget {
    sample().into()
}
```

## Examples

### Beside the picture

They scroll when there are more than fit.

```rust
use crate::ui::{theme::hex, uilayouts::thumbnail_carousel::{Shot, ThumbnailCarousel}};
use incular::prelude::*;

fn sample() -> ThumbnailCarousel {
    // Your pictures go here.
    let shot = |label: &str, from, to| {
        let light = GradientStops::even(&[hex(from), hex(to)]);
        let light = LinearGradient::new(Offset::ZERO, Offset::new(300.0, 200.0), light);
        Shot::new(label, Container::new().background(light))
    };
    ThumbnailCarousel::new(
        "The house",
        Signal::new(0),
        [
            shot("The front", 0x0e_74_90, 0x6e_e7_b7),
            shot("The kitchen", 0xb4_53_09, 0xfd_e0_47),
            shot("The garden", 0x14_53_2d, 0xbe_f2_65),
            shot("The stairs", 0x31_2e_81, 0xf4_72_b6),
        ],
    )
    .height(200.0)
}

pub fn beside() -> Widget {
    sample().beside().into()
}
```

## ui/uilayouts/thumbnail_carousel.rs

```rust
//! One large picture, and small ones of all under or beside it.

use super::super::{
    carousel::Carousel, pressable::Pressable, scroll_area::ScrollArea, theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Shot {
    label: String,
    picture: Widget,
}

impl Shot {
    /// `label` says what is in the picture, which fills its place.
    #[must_use]
    pub fn new(label: impl Into<String>, picture: impl Into<Widget>) -> Self {
        Self {
            label: label.into(),
            picture: picture.into(),
        }
    }
}

/// Which one shows is a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct ThumbnailCarousel {
    label: String,
    current: Signal<usize>,
    shots: Rc<[Shot]>,
    beside: bool,
    height: f32,
}

impl ThumbnailCarousel {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        current: Signal<usize>,
        shots: impl IntoIterator<Item = Shot>,
    ) -> Self {
        Self {
            label: label.into(),
            current,
            shots: shots.into_iter().collect(),
            beside: false,
            height: 240.0,
        }
    }

    /// Puts the small ones beside the large one.
    #[must_use]
    pub const fn beside(mut self) -> Self {
        self.beside = true;
        self
    }

    /// Of the large picture. Defaults to 240.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn small(&self, index: usize, shot: &Shot) -> Widget {
        let on = index == self.current.get();
        let (current, picture) = (self.current.clone(), shot.picture.clone());
        Pressable::new(format!("Show {}", shot.label), move |theme, state| {
            let light = if on || state.hovered { 1.0 } else { 0.5 };
            let picture = AnimatedOpacity::new(light, Duration::from_millis(150), picture.clone());
            let edge = if on {
                theme.foreground
            } else {
                Color::rgba(0, 0, 0, 0)
            };
            Container::new()
                .width(72.0)
                .height(52.0)
                .padding(EdgeInsets::all(3.0))
                .decoration(
                    BoxDecoration::new()
                        .border(Border::new(2.0, edge))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(ClipRRect::new(theme.radius - 3.0, picture))
                .into()
        })
        .semantics(move |semantics| semantics.selected(on))
        .on_press(move || {
            current.set(index);
        })
        .into()
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let mut large = Carousel::new(self.label.clone(), self.current.clone()).height(self.height);
        for shot in self.shots.iter() {
            let shot = shot.clone();
            large = large.slide(move |_| {
                let picture = ClipRRect::new(theme.radius, shot.picture.clone());
                Semantics::new(picture)
                    .role(SemanticRole::Image)
                    .label(shot.label.clone())
                    .container(true)
                    .into()
            });
        }
        let small = self.shots.iter().enumerate();
        let small: Vec<Widget> = small.map(|(index, shot)| self.small(index, shot)).collect();
        if self.beside {
            let small = Column::new(small)
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0);
            let small = SizedBox::new()
                .width(84.0)
                .height(self.height)
                .child(ScrollArea::new(small));
            Row::new([Widget::from(Expanded::new(large)), small.into()])
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(12.0)
                .into()
        } else {
            let small = Row::new(small)
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0);
            let small = Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, 12.0), small);
            Column::new([
                Widget::from(large),
                ScrollArea::new(small).horizontal().into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
        }
    }
}

impl From<ThumbnailCarousel> for Widget {
    fn from(value: ThumbnailCarousel) -> Self {
        Builder::new(move |context| value.build(context)).into()
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
