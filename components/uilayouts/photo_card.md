# Photo card

A photo with its name on a plaque, and a round button that opens up.

```sh
cargo incular add uilayouts/photo_card
```

- Works with incular 0.1.6
- Also adds: marks, motion, pressable, theme

## Usage

```rust
use crate::ui::{theme::hex, uilayouts::photo_card::PhotoCard};
use incular::prelude::*;

fn photo(from: u32, to: u32) -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(400.0, 240.0),
        GradientStops::even(&[hex(from), hex(to)]),
    );
    Container::new().background(light).into()
}

pub fn preview() -> Widget {
    PhotoCard::new("Lighthouse", "Visit", photo(0x0e_74_90, 0xfd_e6_8a), || {}).into()
}
```

## Examples

### With a text

It covers the photo while the card is pointed at.

```rust
use crate::ui::{theme::hex, uilayouts::photo_card::PhotoCard};
use incular::prelude::*;

fn photo(from: u32, to: u32) -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(400.0, 240.0),
        GradientStops::even(&[hex(from), hex(to)]),
    );
    Container::new().background(light).into()
}

pub fn about() -> Widget {
    PhotoCard::new("Ines Marsh", "Meet", photo(0x7f_1d_1d, 0xfb_92_3c), || {})
        .about(
            "Keeps the lamp burning since 1998, and knows every ship by its horn.",
            Color::rgba(154, 52, 18, 255),
        )
        .into()
}
```

## ui/uilayouts/photo_card.rs

```rust
//! A photo with its name on a plaque, and a round button that opens up.

use super::super::{
    marks::{Mark, mark},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

/// It is as wide as its parent.
#[derive(Clone)]
pub struct PhotoCard {
    title: String,
    action: String,
    photo: Widget,
    about: Option<(String, Color)>,
    height: f32,
    on_press: Rc<dyn Fn()>,
}

impl PhotoCard {
    /// `action` is what the button says, such as `Visit`. `photo` fills its
    /// place, so it should crop itself.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        action: impl Into<String>,
        photo: impl Into<Widget>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            action: action.into(),
            photo: photo.into(),
            about: None,
            height: 240.0,
            on_press: Rc::new(on_press),
        }
    }

    /// A text that covers the photo in `color`, a dark one, while the card is
    /// pointed at.
    #[must_use]
    pub fn about(mut self, text: impl Into<String>, color: Color) -> Self {
        self.about = Some((text.into(), color));
        self
    }

    /// Defaults to 240.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn button(&self) -> Widget {
        const ROUND: f32 = 44.0;
        let (action, press) = (self.action.clone(), self.on_press.clone());
        let seen = action.clone();
        Pressable::new(format!("{action} {}", self.title), move |_, state| {
            let open = if state.hovered || state.focus_visible {
                1.0
            } else {
                0.0
            };
            let seen = seen.clone();
            glide(open, open, Duration::from_millis(220), move |open| {
                let word = Text::new(seen.clone())
                    .style(Theme::label(Color::WHITE))
                    .max_lines(Some(1));
                let word = SizedBox::new()
                    .width(open * 52.0)
                    .child(ClipRect::new(Opacity::new(open, word)));
                let inside = Row::new([word.into(), mark(Mark::ArrowRight, 18.0, Color::WHITE)])
                    .main_axis_size(MainAxisSize::Min);
                Container::new()
                    .height(ROUND)
                    .padding(EdgeInsets::symmetric(13.0, 0.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(Color::BLACK)
                            .border_radius(BorderRadius::circular(ROUND / 2.0)),
                    )
                    .child(inside)
                    .into()
            })
        })
        .radius(ROUND / 2.0)
        .on_press(move || press())
        .into()
    }

    fn draw(&self, theme: &Theme, up: f32) -> Widget {
        // The photo comes to rest when it is looked at.
        let photo = Transform::scale(up.mul_add(-0.05, 1.05), self.photo.clone())
            .alignment(Alignment::CENTER);
        let mut layers: Vec<Widget> = vec![Positioned::fill(photo).into()];
        if let Some((text, color)) = &self.about {
            let text = Text::new(text.clone()).style(Theme::text(Color::WHITE));
            let text = Transform::translation(Offset::new(0.0, (1.0 - up) * 24.0), text);
            let cover = Container::new()
                .color(*color)
                .padding(EdgeInsets::only(20.0, 20.0, 20.0, 76.0))
                .alignment(Alignment::BOTTOM_LEFT)
                .child(text);
            // Always there for those who have the card read to them.
            let cover = Opacity::new(up, cover).always_include_semantics(true);
            layers.push(Positioned::fill(cover).into());
        }
        let plaque = Text::new(self.title.clone())
            .style(Theme::title(Color::WHITE))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let plaque = Container::new()
            .padding(EdgeInsets::symmetric(14.0, 10.0))
            .decoration(
                BoxDecoration::new()
                    .color(Color::BLACK)
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(plaque);
        let low = Row::new([Widget::from(Flexible::new(plaque)), self.button()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .spacing(12.0);
        layers.push(
            Positioned::new(low)
                .left(16.0)
                .right(16.0)
                .bottom(16.0)
                .into(),
        );
        let card = SizedBox::new()
            .width(f32::INFINITY)
            .height(self.height)
            .child(Stack::new(layers).clip_behavior(Clip::HardEdge));
        ClipRRect::new(theme.radius * 1.5, card).into()
    }
}

impl From<PhotoCard> for Widget {
    fn from(value: PhotoCard) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |pointed, context| {
                let up = if pointed.get() { 1.0 } else { 0.0 };
                let (own, theme) = (value.clone(), Theme::of(context));
                let (enter, exit) = (pointed.clone(), pointed.clone());
                let card = glide(up, up, Duration::from_millis(300), move |up| {
                    own.draw(&theme, up)
                });
                MouseRegion::new(card)
                    .on_enter(move |_| {
                        enter.set(true);
                    })
                    .on_exit(move |_| {
                        exit.set(false);
                    })
                    .into()
            },
        )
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
