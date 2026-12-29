# Image gallery

Pictures in columns, which open large and can be gone through.

```sh
cargo incular add toolui/image_gallery
```

- Works with incular 0.1.6
- Also adds: button, icon, modal, pressable, theme, toolui/panel

## Usage

```rust
use crate::ui::toolui::image_gallery::{ImageGallery, Picture};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

fn sky(colors: [Color; 2]) -> Widget {
    LayoutBuilder::new(move |_, room| {
        let low = room.max_height();
        let stops = GradientStops::even(&colors);
        let sky = LinearGradient::new(Offset::ZERO, Offset::new(0.0, low), stops);
        Container::new().background(sky).into()
    })
    .into()
}

pub fn preview() -> Widget {
    let picture = |caption: &str, shape: f32, colors: [Color; 2]| {
        Picture::new(caption, shape, move || sky(colors)).source("skies.example")
    };
    let (night, violet) = (Color::rgba(30, 27, 75, 255), Color::rgba(124, 58, 237, 255));
    let (gold, rose) = (
        Color::rgba(251, 191, 36, 255),
        Color::rgba(244, 114, 182, 255),
    );
    let (sea, mint) = (
        Color::rgba(14, 116, 144, 255),
        Color::rgba(110, 231, 183, 255),
    );
    ImageGallery::new(
        "Skies",
        [
            picture("Before the sun", 1.4, [night, violet]),
            picture("First light", 0.9, [violet, rose]),
            picture("Morning", 1.2, [rose, gold]),
            picture("Over the bay", 0.85, [sea, mint]),
            picture("Haze", 1.6, [mint, gold]),
            picture("Last ferry", 0.95, [gold, night]),
        ],
    )
    .into()
}
```

## ui/toolui/image_gallery.rs

```rust
//! Pictures in columns, which open large and can be gone through.

use super::{
    super::{
        button::{Button, ButtonVariant},
        icon::{Glyph, icon},
        modal::Modal,
        pressable::Pressable,
        theme::Theme,
    },
    panel::{heading, stack},
};
use incular::prelude::*;
use std::rc::Rc;

/// A picture with what it shows.
#[derive(Clone)]
pub struct Picture {
    caption: String,
    source: Option<String>,
    shape: f32,
    build: Rc<dyn Fn() -> Widget>,
}

impl Picture {
    /// `shape` is the width of the picture over its height. `build` makes it
    /// for any size.
    #[must_use]
    pub fn new(
        caption: impl Into<String>,
        shape: f32,
        build: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            caption: caption.into(),
            source: None,
            shape: shape.max(0.1),
            build: Rc::new(build),
        }
    }

    /// Where it is from, shown when it is large.
    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }
}

#[derive(Clone)]
pub struct ImageGallery {
    title: String,
    pictures: Rc<[Picture]>,
    columns: usize,
}

/// The pictures of each column: each goes where there is the most room left.
fn columns(shapes: &[f32], count: usize) -> Vec<Vec<usize>> {
    let mut columns = vec![(0.0_f32, Vec::new()); count.max(1)];
    for (index, shape) in shapes.iter().enumerate() {
        let least = columns
            .iter_mut()
            .min_by(|one, other| one.0.total_cmp(&other.0));
        if let Some((high, column)) = least {
            *high += 1.0 / shape;
            column.push(index);
        }
    }
    columns.into_iter().map(|(_, column)| column).collect()
}

impl ImageGallery {
    #[must_use]
    pub fn new(title: impl Into<String>, pictures: impl IntoIterator<Item = Picture>) -> Self {
        Self {
            title: title.into(),
            pictures: pictures.into_iter().collect(),
            columns: 3,
        }
    }

    /// Defaults to 3.
    #[must_use]
    pub const fn columns(mut self, columns: usize) -> Self {
        self.columns = columns;
        self
    }

    fn small(&self, index: usize, shown: &Signal<usize>, open: &Signal<bool>) -> Widget {
        let picture = self.pictures[index].clone();
        let (shown, open) = (shown.clone(), open.clone());
        let label = format!("Enlarge {}", picture.caption);
        Pressable::new(label, move |theme, state| {
            let light = if state.hovered { 0.85 } else { 1.0 };
            let image = AspectRatio::new(picture.shape, (picture.build)());
            let image = ClipRRect::new(BorderRadius::circular(theme.radius), image);
            Opacity::new(light, image).into()
        })
        .on_press(move || {
            shown.set(index);
            open.set(true);
        })
        .into()
    }

    /// The picture that is shown large, as wide as fits into `window`.
    fn large(&self, shown: &Signal<usize>, open: &Signal<bool>, window: Size) -> Widget {
        /// What is left for the caption, the buttons and the edges.
        const ROOM: Size = Size {
            width: 64.0,
            height: 180.0,
        };
        let count = self.pictures.len();
        let index = shown.get();
        let Some(picture) = self.pictures.get(index) else {
            return SizedBox::shrink().into();
        };
        let (wide, high) = (window.width - ROOM.width, window.height - ROOM.height);
        let width = wide.min(high.max(80.0) * picture.shape).max(80.0);
        let image = Semantics::new(AspectRatio::new(picture.shape, (picture.build)()))
            .role(SemanticRole::Image)
            .label(picture.caption.clone())
            .container(true);
        let step = |label: &str, glyph: Glyph, step: usize| {
            let shown = shown.clone();
            Button::icon(label, move |color| icon(glyph, 16.0, color))
                .variant(ButtonVariant::Secondary)
                .on_press(move || {
                    shown.update(|shown| *shown = (*shown + step) % count);
                })
        };
        let close = open.clone();
        let close = Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
            .variant(ButtonVariant::Secondary)
            .on_press(move || {
                close.set(false);
            });
        let white = |text: String, light: u8| {
            Text::new(text).style(Theme::text(Color::rgba(255, 255, 255, light)))
        };
        let mut lines = vec![white(picture.caption.clone(), 255)];
        lines.extend(picture.source.clone().map(|source| white(source, 180)));
        let lines = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let mut buttons = vec![Widget::from(Expanded::new(lines))];
        if count > 1 {
            buttons.push(step("Previous", Glyph::ChevronLeft, count - 1).into());
            buttons.push(step("Next", Glyph::ChevronRight, 1).into());
        }
        buttons.push(close.into());
        let low = Row::new(buttons).spacing(8.0);
        let low = SizedBox::new().width(wide.clamp(80.0, 640.0)).child(low);
        Column::new([
            Widget::from(SizedBox::new().width(width).child(image)),
            low.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
    }

    fn build(&self, shown: &Signal<usize>, open: &Signal<bool>, theme: &Theme) -> Widget {
        const GAP: f32 = 8.0;
        let shapes: Vec<f32> = self.pictures.iter().map(|picture| picture.shape).collect();
        let columns = columns(&shapes, self.columns);
        let columns = columns.iter().map(|column| {
            let pictures = column.iter().map(|index| self.small(*index, shown, open));
            Expanded::new(stack(pictures, GAP))
        });
        let columns = Row::new(columns)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(GAP);
        let count = format!("{} pictures", self.pictures.len());
        let (own, large, shut) = (self.clone(), shown.clone(), open.clone());
        let modal = Modal::new(self.title.clone(), open.clone(), move |_, window| {
            own.large(&large, &shut, window)
        })
        .dim(225);
        stack(
            [
                heading(theme, &self.title, Some(&count)),
                Stack::new([Widget::from(columns), modal.into()]).into(),
            ],
            12.0,
        )
    }
}

impl From<ImageGallery> for Widget {
    fn from(value: ImageGallery) -> Self {
        Self::with_mounted_value(
            || (Signal::new(0), Signal::new(false)),
            move |(shown, open), context| value.build(shown, open, &Theme::of(context)),
        )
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
