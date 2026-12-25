# Image accordion

Tall pictures side by side; the chosen one opens wide.

```sh
cargo incular add uilayouts/image_accordion
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::{theme::hex, uilayouts::image_accordion::{ImageAccordion, Picture}};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |color| Container::new().color(color);
    ImageAccordion::new(
        Signal::new(1),
        [
            Picture::new("Mountains", "Above the clouds", picture(hex(0x4d_7c_a8))),
            Picture::new(
                "Forest",
                "Early in the morning, after rain",
                picture(hex(0x4a_7a_55)),
            ),
            Picture::new("Desert", "Sand up to the sky", picture(hex(0xc2_8b_4e))),
            Picture::new("City", "Lights at night", picture(hex(0x5b_4b_8a))),
        ],
    )
    .into()
}
```

## ui/uilayouts/image_accordion.rs

```rust
//! Tall pictures side by side; the chosen one opens wide.

use super::super::{
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Picture {
    title: String,
    description: String,
    picture: Widget,
}

impl Picture {
    /// `picture` fills its place, so it should crop itself.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        picture: impl Into<Widget>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            picture: picture.into(),
        }
    }

    fn draw(&self, open: bool, wide: f32) -> Widget {
        let shade = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, 96.0),
            GradientStops::even(&[Color::rgba(0, 0, 0, 0), Color::rgba(0, 0, 0, 200)]),
        );
        let words = Column::new([
            Text::new(self.title.clone())
                .style(Theme::title(Color::WHITE))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
            Text::new(self.description.clone())
                .style(Theme::text(hex(0xe5_e5_e5)))
                .max_lines(Some(2))
                .overflow(TextOverflow::Ellipsis),
        ])
        .main_axis_size(MainAxisSize::Min)
        .main_axis_alignment(MainAxisAlignment::End)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        // As wide as the open picture, so that no line breaks while it moves.
        let caption = Container::new()
            .width(wide)
            .height(96.0)
            .padding(EdgeInsets::all(16.0))
            .alignment(Alignment::BOTTOM_LEFT)
            .background(shade)
            .child(words);
        Stack::new([
            Positioned::fill(self.picture.clone()),
            Positioned::new(AnimatedOpacity::new(
                if open { 1.0 } else { 0.0 },
                SPEED,
                caption,
            ))
            .left(0.0)
            .bottom(0.0),
        ])
        .clip_behavior(Clip::HardEdge)
        .into()
    }
}

const SPEED: Duration = Duration::from_millis(350);

/// Which one is open is a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct ImageAccordion {
    selected: Signal<usize>,
    pictures: Rc<[Picture]>,
    height: f32,
}

impl ImageAccordion {
    #[must_use]
    pub fn new(selected: Signal<usize>, pictures: impl IntoIterator<Item = Picture>) -> Self {
        Self {
            selected,
            pictures: pictures.into_iter().collect(),
            height: 260.0,
        }
    }

    /// The default is 260.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn lay_out(&self, width: f32) -> Widget {
        const NARROW: f32 = 48.0;
        const GAP: f32 = 6.0;
        let selected = self.selected.get();
        let others: f32 = self.pictures.iter().skip(1).map(|_| NARROW + GAP).sum();
        let wide = (width - others).max(NARROW);
        let pictures = self.pictures.iter().enumerate().map(|(index, picture)| {
            let (open, signal, shown) = (index == selected, self.selected.clone(), picture.clone());
            let height = self.height;
            Pressable::new(picture.title.clone(), move |theme, _| {
                let radius = theme.radius * 1.5;
                AnimatedContainer::new(SPEED)
                    .width(if open { wide } else { NARROW })
                    .height(height)
                    .child(ClipRRect::new(radius, shown.draw(open, wide)))
                    .into()
            })
            .radius(12.0)
            .semantics({
                let description = picture.description.clone();
                move |semantics| semantics.expanded(open).description(description.clone())
            })
            .on_press(move || {
                signal.set(index);
            })
        });
        Row::new(pictures)
            .main_axis_size(MainAxisSize::Min)
            .spacing(GAP)
            .into()
    }
}

impl From<ImageAccordion> for Widget {
    fn from(value: ImageAccordion) -> Self {
        let height = value.height;
        let pictures = LayoutBuilder::new(move |_, constraints| {
            let (value, width) = (value.clone(), constraints.max_width());
            Builder::new(move |_| value.lay_out(width)).into()
        });
        SizedBox::new().height(height).child(pictures).into()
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
