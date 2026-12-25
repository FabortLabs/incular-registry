# Count badge

A dot or a number at the corner of something, for what is new there.

```sh
cargo incular add smoothui/count_badge
```

- Works with incular 0.1.6
- Also adds: letters, motion, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    smoothui::count_badge::CountBadge,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let count = Signal::new(3);
    let more = count.clone();
    let button = Button::new("Messages")
        .variant(ButtonVariant::Outline)
        .on_press(move || more.update(|count| *count += 1));
    let read = count.clone();
    let clear = Button::new("Read all")
        .variant(ButtonVariant::Ghost)
        .on_press(move || {
            read.set(0);
        });
    Row::new([Widget::from(CountBadge::new(count, button)), clear.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
```

## Examples

### Dot

```rust
use crate::ui::{avatar::Avatar, smoothui::count_badge::CountBadge};
use incular::prelude::*;

pub fn dot() -> Widget {
    let face = Avatar::new("Ada Holt").size(44.0);
    CountBadge::new(Signal::new(1), face)
        .inset(6.0)
        .dot(true)
        .ping(true)
        .into()
}
```

### Corners

```rust
use crate::ui::{avatar::Avatar, smoothui::count_badge::{Corner, CountBadge}};
use incular::prelude::*;

pub fn corners() -> Widget {
    let corners = [
        (Corner::TopLeft, 7),
        (Corner::TopRight, 42),
        (Corner::BottomLeft, 250),
        (Corner::BottomRight, 1),
    ];
    let badges = corners.map(|(corner, count)| {
        let face = Avatar::new("Tom Reed").size(44.0);
        CountBadge::new(Signal::new(count), face)
            .corner(corner)
            .inset(4.0)
    });
    Wrap::new(badges).spacing(32.0).into()
}
```

## ui/smoothui/count_badge.rs

```rust
//! A dot or a number at the corner of something, for what is new there.

use super::super::{
    letters::position,
    motion::{Looping, glide},
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{AnimatedSwitcher, KeyedSubtree, ValueKey},
};
use std::time::Duration;

/// Where on its child the badge is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Corner {
    #[default]
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
}

/// The number is a signal you own. Nothing shows at 0.
#[derive(Clone)]
pub struct CountBadge {
    child: Widget,
    count: Signal<usize>,
    most: usize,
    dot: bool,
    ping: bool,
    corner: Corner,
    inset: f32,
}

impl CountBadge {
    #[must_use]
    pub fn new(count: Signal<usize>, child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            count,
            most: 99,
            dot: false,
            ping: false,
            corner: Corner::default(),
            inset: 0.0,
        }
    }

    /// Larger numbers show as this one and a plus. Defaults to 99.
    #[must_use]
    pub const fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    /// Shows a dot in place of the number.
    #[must_use]
    pub const fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    /// Whether rings go out from it.
    #[must_use]
    pub const fn ping(mut self, ping: bool) -> Self {
        self.ping = ping;
        self
    }

    #[must_use]
    pub const fn corner(mut self, corner: Corner) -> Self {
        self.corner = corner;
        self
    }

    /// Moves it in from the corner, for a round child. About a seventh of the
    /// child's size puts it on the edge of the circle.
    #[must_use]
    pub const fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    fn badge(&self, theme: &Theme, count: usize) -> Widget {
        let text = if count > self.most {
            format!("{}+", self.most)
        } else {
            count.to_string()
        };
        let (width, height) = if self.dot {
            (10.0, 10.0)
        } else {
            (position(text.len()).mul_add(7.0, 13.0), 20.0)
        };
        let round = BorderRadius::circular(height / 2.0);
        let shape = move |color| {
            Container::new()
                .width(width)
                .height(height)
                .decoration(BoxDecoration::new().color(color).border_radius(round))
        };
        let mut layers: Vec<Widget> = Vec::new();
        let color = theme.destructive;
        if self.ping {
            layers.push(
                Looping::new(Duration::from_millis(1_400), move |phase| {
                    let ring = Transform::scale(phase.mul_add(0.9, 1.0), shape(color));
                    Opacity::new((1.0 - phase) * 0.5, ring).into()
                })
                .still(1.0)
                .into(),
            );
        }
        let mark = if self.dot {
            shape(color)
        } else {
            let text = Text::new(text).style(
                Theme::small(theme.destructive_foreground)
                    .font_size(12.0)
                    .font_weight(FontWeight::W600),
            );
            // Each number slides over the one before.
            let text = KeyedSubtree::new(ValueKey::new(count), text);
            let text = AnimatedSwitcher::new(Duration::from_millis(180), Some(text.into()));
            shape(color).child(Center::new(text))
        };
        layers.push(mark.into());
        Stack::new(layers).clip_behavior(Clip::None).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let count = self.count.get();
        // It keeps its last number while it goes away.
        let badge = self.badge(theme, count.max(1));
        let shown = if count > 0 { 1.0 } else { 0.0 };
        let badge = glide(
            shown,
            shown,
            Duration::from_millis(180),
            move |shown: f32| {
                Opacity::new(
                    shown,
                    Transform::scale(shown.mul_add(0.4, 0.6), badge.clone()),
                )
                .into()
            },
        );
        let out = self.inset - 5.0;
        let place = Positioned::new(IgnorePointer::new(badge));
        let place = match self.corner {
            Corner::TopRight => place.top(out).right(out),
            Corner::TopLeft => place.top(out).left(out),
            Corner::BottomRight => place.bottom(out).right(out),
            Corner::BottomLeft => place.bottom(out).left(out),
        };
        let said = match count {
            0 => String::new(),
            _ if self.dot => "Something new".to_string(),
            1 => "1 notification".to_string(),
            _ => format!("{count} notifications"),
        };
        let place: Widget = place.into();
        let said = Semantics::new(SizedBox::new().width(1.0).height(1.0))
            .role(SemanticRole::Status)
            .label(said)
            .live_region(true)
            .container(true);
        Stack::new([self.child.clone(), said.into(), place])
            .clip_behavior(Clip::None)
            .into()
    }
}

impl From<CountBadge> for Widget {
    fn from(value: CountBadge) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
