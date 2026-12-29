# Comment pin

A marker on a drawing or a page, where people comment.

```sh
cargo incular add astryx/comment_pin
```

- Works with incular 0.1.6
- Also adds: avatar, pressable, theme

## Usage

```rust
use crate::ui::{astryx::comment_pin::CommentPin, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(None);
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let pin = |index: usize| {
            let (open, now) = (open.clone(), open.get());
            let press = move || {
                open.set((now != Some(index)).then_some(index));
            };
            let pin = match index {
                0 => CommentPin::new("About the roof", ["Ines Marsh"], press).unread(true),
                1 => CommentPin::new("About the door", ["Tom Reed", "Ada Holt"], press).threads(2),
                _ => {
                    let people = ["Ada Holt", "Ines Marsh", "Tom Reed", "Bo Lind"];
                    CommentPin::new("About the garden", people, press).threads(7)
                }
            };
            pin.current(now == Some(index))
        };
        let plan = Container::new().width(420.0).height(220.0).decoration(
            BoxDecoration::new()
                .color(theme.muted)
                .border_radius(BorderRadius::circular(theme.radius)),
        );
        let at = |index, left, top| {
            let pin = Positioned::new(pin(index)).left(left).top(top);
            Widget::from(pin)
        };
        Stack::new([
            plan.into(),
            at(0, 60.0, 40.0),
            at(1, 230.0, 84.0),
            at(2, 110.0, 150.0),
        ])
        .into()
    })
    .into()
}
```

## ui/astryx/comment_pin.rs

```rust
//! A marker on a drawing or a page, where people comment.

use super::super::{
    avatar::{Avatar, AvatarStack},
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::prelude::*;
use std::rc::Rc;

/// The faces of the people who commented there. Put it in a `Stack`, or let
/// it open a popover with the comments.
#[derive(Clone)]
pub struct CommentPin {
    label: String,
    people: Vec<String>,
    threads: usize,
    unread: bool,
    current: bool,
    on_press: Rc<dyn Fn()>,
}

impl CommentPin {
    /// `label` says what it is about, and `people` are names, the one who
    /// started first. Only the first few are shown.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        people: impl IntoIterator<Item = impl Into<String>>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            people: people.into_iter().map(Into::into).collect(),
            threads: 1,
            unread: false,
            current: false,
            on_press: Rc::new(on_press),
        }
    }

    /// How many threads it stands for. The number shows when there are more
    /// than one.
    #[must_use]
    pub const fn threads(mut self, threads: usize) -> Self {
        self.threads = threads;
        self
    }

    /// Adds a dot, for comments that have not been read.
    #[must_use]
    pub const fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }

    /// Outlines it while its comments are open.
    #[must_use]
    pub const fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    fn draw(&self, theme: &Theme, hovered: bool) -> Widget {
        let faces = self.people.iter().cloned().map(Avatar::new);
        let mut parts: Vec<Widget> = vec![AvatarStack::new(faces).size(22.0).most(3).into()];
        if self.threads > 1 {
            let count = Text::new(self.threads.to_string())
                .style(Theme::small(theme.popover_foreground).font_weight(FontWeight::W600));
            parts.push(count.into());
        }
        if self.unread {
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(theme.ring)
                    .border_radius(BorderRadius::circular(4.0)),
            );
            parts.push(dot.into());
        }
        let ring = if self.current {
            Border::new(2.0, theme.ring)
        } else {
            Border::new(1.0, theme.border)
        };
        let color = if hovered {
            mix(theme.popover, theme.accent, 100)
        } else {
            theme.popover
        };
        let end = if self.unread || self.threads > 1 {
            9.0
        } else {
            4.0
        };
        // The border is inside of the box, so the content does not move when
        // it gets wider.
        Container::new()
            .height(32.0)
            .padding(EdgeInsets::only(4.0, 0.0, end, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(16.0))
                    .box_shadow(Theme::elevation()),
            )
            .foreground_decoration(
                BoxDecoration::new()
                    .border(ring)
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(
                Row::new(parts)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(6.0),
            )
            .into()
    }
}

impl From<CommentPin> for Widget {
    fn from(value: CommentPin) -> Self {
        let mut label = value.label.clone();
        if value.threads > 1 {
            label = format!("{label}, {} threads", value.threads);
        }
        if value.unread {
            label.push_str(", unread");
        }
        let press = value.on_press.clone();
        Pressable::new(label, move |theme, state| value.draw(theme, state.hovered))
            .radius(16.0)
            .on_press(move || press())
            .into()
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
