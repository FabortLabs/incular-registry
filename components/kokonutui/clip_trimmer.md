# Clip trimmer

Cuts a clip: the part between two handles is kept.

```sh
cargo incular add kokonutui/clip_trimmer
```

- Works with incular 0.1.6
- Also adds: letters, pressable, theme

## Usage

```rust
use crate::ui::{kokonutui::clip_trimmer::ClipTrimmer, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new((Duration::from_secs(6), Duration::from_secs(21))),
        |kept, _| {
            let sky = [
                0x001e_3a8a,
                0x003b_82f6,
                0x0093_c5fd,
                0x00fd_e68a,
                0x00fb_923c,
                0x00be_123c,
            ];
            let frames = sky.map(|color| {
                Container::new()
                    .background(LinearGradient::new(
                        Offset::ZERO,
                        Offset::new(0.0, 60.0),
                        GradientStops::even(&[hex(color), hex(0x001f_2937)]),
                    ))
                    .child(SizedBox::expand())
            });
            ClipTrimmer::new("Clip", Duration::from_secs(30), kept.clone(), frames).into()
        },
    )
}
```

## ui/kokonutui/clip_trimmer.rs

```rust
//! Cuts a clip: the part between two handles is kept.

use super::super::{
    letters::position,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::HitTestBehavior};
use std::{rc::Rc, time::Duration};

/// What is kept, from its start to its end.
pub type Kept = (Duration, Duration);

#[derive(Clone)]
pub struct ClipTrimmer {
    label: String,
    length: Duration,
    kept: Signal<Kept>,
    frames: Rc<[Widget]>,
    least: Duration,
    width: f32,
}

const HANDLE: f32 = 16.0;
const HEIGHT: f32 = 60.0;

/// `time` as minutes, seconds and tenths: "1:04.5".
#[must_use]
pub fn clock(time: Duration) -> String {
    let tenths = time.as_millis() / 100;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

impl ClipTrimmer {
    /// `frames` are pictures of the clip from its start to its end, which
    /// fill their places.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        length: Duration,
        kept: Signal<Kept>,
        frames: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            label: label.into(),
            length,
            kept,
            frames: frames.into_iter().map(Into::into).collect(),
            least: Duration::from_secs(1),
            width: 360.0,
        }
    }

    /// The shortest part that can be kept. Defaults to 1 second.
    #[must_use]
    pub const fn least(mut self, least: Duration) -> Self {
        self.least = least;
        self
    }

    /// Defaults to 360.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Moves one of the ends by some seconds.
    fn change(&self, start: bool, seconds: f32) {
        let step = Duration::from_secs_f32(seconds.abs()).as_millis();
        let step = Duration::from_millis(u64::try_from(step).unwrap_or(u64::MAX));
        let by = |time: Duration| {
            if seconds < 0.0 {
                time.saturating_sub(step)
            } else {
                time + step
            }
        };
        self.kept.update(|(from, to)| {
            if start {
                *from = by(*from).min(to.saturating_sub(self.least));
            } else {
                *to = by(*to).max(*from + self.least).min(self.length);
            }
        });
    }

    fn handle(&self, start: bool, at: f32, focus: &FocusNode) -> Widget {
        const COLOR: Color = hex(0x00fa_cc15);
        let (from, to) = self.kept.get();
        let time = clock(if start { from } else { to });
        let keys = self.clone();
        let (less, more) = (self.clone(), self.clone());
        let name = if start { "Start" } else { "End" };
        let handle = Pressable::new(format!("{name} of {}", self.label), move |_, _| {
            let grip = Container::new().width(3.0).height(22.0).decoration(
                BoxDecoration::new()
                    .color(hex(0x0042_2006))
                    .border_radius(BorderRadius::circular(1.5)),
            );
            let corner = Radius::circular(8.0);
            let corners = if start {
                BorderRadius::horizontal(corner, Radius::ZERO)
            } else {
                BorderRadius::horizontal(Radius::ZERO, corner)
            };
            Container::new()
                .width(HANDLE)
                .height(HEIGHT)
                .alignment(Alignment::CENTER)
                .decoration(BoxDecoration::new().color(COLOR).border_radius(corners))
                .child(grip)
                .into()
        })
        .radius(8.0)
        .focus_node(focus.clone())
        .on_key(move |event| {
            let by = match event.code {
                Code::ArrowLeft | Code::ArrowDown => -0.1,
                Code::ArrowRight | Code::ArrowUp => 0.1,
                Code::PageDown => -1.0,
                Code::PageUp => 1.0,
                Code::Home => -keys.length.as_secs_f32(),
                Code::End => keys.length.as_secs_f32(),
                _ => return false,
            };
            keys.change(start, by);
            true
        })
        .semantics(move |semantics| {
            let (less, more) = (less.clone(), more.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(time.clone())
                .on_increase(move || more.change(start, 0.1))
                .on_decrease(move || less.change(start, -0.1))
        });
        let pressed = focus.clone();
        let (drag, scale) = (self.clone(), self.length.as_secs_f32() / self.width);
        let handle = GestureDetector::new(handle)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_down(move |_| pressed.request_focus())
            .on_horizontal_drag_update(move |event| drag.change(start, event.delta.x * scale));
        let handle = MouseRegion::new(handle).cursor(MouseCursor::ResizeHorizontal);
        Positioned::new(handle).left(at).top(0.0).into()
    }

    fn build(&self, focus: &[FocusNode; 2], theme: &Theme) -> Widget {
        let (from, to) = self.kept.get();
        let share = |time: Duration| {
            time.as_secs_f32() / self.length.as_secs_f32().max(f32::EPSILON) * self.width
        };
        let (left, right) = (share(from) + HANDLE, share(to) + HANDLE);
        let each = self.width / position(self.frames.len().max(1));
        let frames = self.frames.iter().map(|frame| {
            SizedBox::new()
                .width(each)
                .height(HEIGHT)
                .child(frame.clone())
        });
        let frames = Positioned::new(Row::new(frames)).left(HANDLE).top(0.0);
        let shade = |left: f32, width: f32| {
            let shade = Container::new().color(Color::rgba(0, 0, 0, 150));
            Positioned::new(IgnorePointer::new(shade))
                .left(left)
                .top(0.0)
                .width(width.max(0.0))
                .height(HEIGHT)
        };
        let edge = BorderSide::solid(hex(0x00fa_cc15), 3.0);
        let edge = Container::new().decoration(BoxDecoration::new().border(Border {
            top: edge,
            bottom: edge,
            ..Border::default()
        }));
        let edge = Positioned::new(IgnorePointer::new(edge))
            .left(left)
            .top(0.0)
            .width((right - left).max(0.0))
            .height(HEIGHT);
        let strip = SizedBox::new()
            .width(HANDLE.mul_add(2.0, self.width))
            .height(HEIGHT)
            .child(Stack::new([
                frames.into(),
                shade(HANDLE, left - HANDLE).into(),
                shade(right, HANDLE + self.width - right).into(),
                edge.into(),
                self.handle(true, left - HANDLE, &focus[0]),
                self.handle(false, right, &focus[1]),
            ]));
        let words = |text: String| Text::new(text).style(Theme::small(theme.muted_foreground));
        let times = Row::new([
            words(clock(from)),
            words(format!("{} kept", clock(to.saturating_sub(from)))),
            words(clock(to)),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let times = SizedBox::new()
            .width(HANDLE.mul_add(2.0, self.width))
            .child(times);
        let all = Column::new([strip, times])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<ClipTrimmer> for Widget {
    fn from(value: ClipTrimmer) -> Self {
        Self::with_mounted_value(
            || [FocusNode::new(), FocusNode::new()],
            move |focus, context| value.build(focus, &Theme::of(context)),
        )
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
