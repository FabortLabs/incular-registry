# Genie

A window that is sucked into its place in the dock, and comes out again.

```sh
cargo incular add uilayouts/genie
```

- Works with incular 0.1.6
- Also adds: motion

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    theme::{Theme, hex},
    uilayouts::genie::Genie,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(true);
    let size = Size::new(340.0, 200.0);
    let shut = open.clone();
    let window = Builder::new(move |context| {
        let theme = Theme::of(context);
        let shut = shut.clone();
        let bar = Row::new([Text::new("Notes").style(Theme::label(theme.card_foreground))]);
        let close = Button::new("Minimise")
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                shut.set(false);
            });
        let words = Text::new("Press the button and watch it go into the dock.")
            .style(Theme::text(theme.muted_foreground));
        let parts = Column::new([
            Widget::from(bar),
            words.into(),
            Spacer::new().into(),
            close.into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0);
        Container::new()
            .padding(EdgeInsets::all(20.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(parts)
            .into()
    });
    let genie = Genie::new(window, size, open.clone()).dock(170.0, 44.0, 24.0);
    let back = Button::icon("Notes", |_| {
        Container::new()
            .width(20.0)
            .height(20.0)
            .decoration(
                BoxDecoration::new()
                    .color(hex(0xf5_9e_0b))
                    .border_radius(BorderRadius::circular(5.0)),
            )
            .into()
    })
    .variant(ButtonVariant::Outline)
    .on_press(move || {
        open.update(|open| *open = !*open);
    });
    Column::new([Widget::from(genie), back.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}
```

## ui/uilayouts/genie.rs

```rust
//! A window that is sucked into its place in the dock, and comes out again.

use super::super::motion::glide;
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, IgnorePointer, OverflowBox},
};
use std::time::Duration;

/// The strips that the window is cut into while it moves.
const STRIPS: u16 = 36;

/// `window` shows while `open` is true. Below it, there is as much room as
/// you give it with [`Self::dock`], for what opens it again.
///
/// While it moves, the window is drawn in strips, so it is built anew: keep
/// what it must remember in signals that you own.
#[derive(Clone)]
pub struct Genie {
    window: Widget,
    size: Size,
    open: Signal<bool>,
    /// The middle and the width of its place in the dock.
    place: (f32, f32),
    below: f32,
}

impl Genie {
    #[must_use]
    pub fn new(window: impl Into<Widget>, size: Size, open: Signal<bool>) -> Self {
        Self {
            window: window.into(),
            size,
            open,
            place: (size.width / 2.0, 40.0),
            below: 60.0,
        }
    }

    /// Where in the dock it goes: the `middle` of that place from the left
    /// edge of the window, how `wide` it is, and how far `below` the window.
    #[must_use]
    pub const fn dock(mut self, middle: f32, wide: f32, below: f32) -> Self {
        self.place = (middle, wide);
        self.below = below;
        self
    }

    /// The strips when `gone` of the way is behind it.
    fn strips(&self, gone: f32) -> Vec<Widget> {
        let end = self.size.height + self.below;
        // First its foot narrows, then all of it slides down.
        let narrow = smooth(gone / 0.45);
        let down = smooth((gone - 0.25) / 0.75);
        let thick = self.size.height / f32::from(STRIPS);
        let (middle, wide) = self.place;
        let strips = (0..STRIPS).filter_map(|strip| {
            let from = f32::from(strip) * thick;
            let top = down.mul_add(end, from);
            if top >= end {
                return None;
            }
            let share = narrow * smooth(top / end);
            let left = (middle - wide / 2.0) * share;
            let right = (middle + wide / 2.0 - self.size.width).mul_add(share, self.size.width);
            let part = Transform::translation(Offset::new(0.0, -from), self.window.clone());
            let part = OverflowBox::new(part)
                .alignment(Alignment::TOP_LEFT)
                .max_height(self.size.height);
            // A little higher than its share, so that no gaps show.
            let high = (thick + 0.6).min(end - top);
            let part = SizedBox::new()
                .width(self.size.width)
                .height(high)
                .child(ClipRect::new(part));
            let part = Transform::scale_non_uniform((right - left) / self.size.width, 1.0, part)
                .alignment(Alignment::TOP_LEFT);
            Some(Positioned::new(part).left(left).top(top).into())
        });
        strips.collect()
    }
}

/// From 0 to 1, slow at both ends.
fn smooth(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * part.mul_add(-2.0, 3.0)
}

impl From<Genie> for Widget {
    fn from(value: Genie) -> Self {
        let size = Size::new(value.size.width, value.size.height + value.below);
        let shown = Builder::new(move |_| {
            let to = if value.open.get() { 0.0 } else { 1.0 };
            let own = value.clone();
            glide(to, to, Duration::from_millis(650), move |gone| {
                if gone <= 0.0 {
                    let window = SizedBox::new()
                        .width(own.size.width)
                        .height(own.size.height);
                    return Align::new(Alignment::TOP_LEFT, window.child(own.window.clone()))
                        .into();
                }
                let strips = Stack::new(own.strips(gone)).clip_behavior(Clip::HardEdge);
                IgnorePointer::new(ExcludeSemantics::new(strips)).into()
            })
        });
        SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(shown)
            .into()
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
