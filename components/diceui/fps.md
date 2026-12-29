# Fps

How many frames a second the app draws: a tool for those who make it.

```sh
cargo incular add diceui/fps
```

- Works with incular 0.1.6
- Also adds: drawing, motion, theme

## Usage

```rust
use crate::ui::{diceui::fps::Fps, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let page = Text::new("Your app").style(Theme::text(theme.muted_foreground));
        let page = Container::new()
            .width(340.0)
            .height(180.0)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Center::new(page));
        let meter = Positioned::new(Fps::new()).right(10.0).top(10.0);
        Stack::new([page.into(), Widget::from(meter)]).into()
    })
    .into()
}
```

## ui/diceui/fps.rs

```rust
//! How many frames a second the app draws: a tool for those who make it.

use super::super::{
    drawing::drawing,
    motion::Looping,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{cell::RefCell, collections::VecDeque, time::Duration};

/// Put it over a corner of your app in a `Stack`. It asks for a frame all the
/// time, so take it out of what you ship.
#[derive(Clone)]
pub struct Fps {
    warning: u16,
    error: u16,
}

impl Default for Fps {
    fn default() -> Self {
        Self::new()
    }
}

impl Fps {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            warning: 50,
            error: 30,
        }
    }

    /// Below which rates it gets yellow and red.
    #[must_use]
    pub const fn limits(mut self, warning: u16, error: u16) -> Self {
        self.warning = warning;
        self.error = error;
        self
    }

    fn color(&self, rate: f32) -> Color {
        if rate < f32::from(self.error) {
            hex(0xef_44_44)
        } else if rate < f32::from(self.warning) {
            hex(0xf5_9e_0b)
        } else {
            hex(0x22_c5_5e)
        }
    }
}

/// The frames of the last moment.
#[derive(Default)]
struct Frames {
    last: Option<f32>,
    /// How long each took, in seconds.
    times: VecDeque<f32>,
}

/// The clock of the frames starts again after this.
const ROUND: Duration = Duration::from_secs(10);
/// How many frames are looked back at.
const FRAMES: usize = 60;

impl Frames {
    /// `now` is the part of [`ROUND`] at which there was a frame.
    fn count(&mut self, now: f32) {
        if let Some(last) = self.last.replace(now) {
            let time = (now - last).rem_euclid(1.0) * ROUND.as_secs_f32();
            // Nothing new was drawn.
            if time <= 0.0 {
                return;
            }
            if self.times.len() == FRAMES {
                self.times.pop_front();
            }
            self.times.push_back(time);
        }
    }

    fn rate(&self) -> Option<f32> {
        let all: f32 = self.times.iter().sum();
        let count = u16::try_from(self.times.len()).ok()?;
        (all > 0.0).then(|| f32::from(count) / all)
    }
}

#[derive(PartialEq)]
struct Graph {
    times: Vec<f32>,
    color: Color,
}

fn draw(graph: &Graph, canvas: &mut Canvas, size: Size) {
    /// The time of a frame that reaches the top.
    const TOP: f32 = 0.05;
    let paint = Paint::new().color(graph.color);
    let places = (0_u16..).map(f32::from);
    for (at, time) in places.zip(&graph.times) {
        let height = (time / TOP).min(1.0) * size.height;
        let bar = Rect::from_origin_size(
            Offset::new(at, size.height - height),
            Size::new(1.0, height),
        );
        canvas.draw_rect(bar, &paint);
    }
}

impl From<Fps> for Widget {
    fn from(value: Fps) -> Self {
        Self::with_mounted_value(
            || std::rc::Rc::new(RefCell::new(Frames::default())),
            move |frames, context| {
                let (theme, frames, value) = (Theme::of(context), frames.clone(), value.clone());
                let meter = Looping::new(ROUND, move |now| {
                    let mut frames = frames.borrow_mut();
                    frames.count(now);
                    let rate = frames.rate();
                    let color = rate.map_or(theme.muted_foreground, |rate| value.color(rate));
                    let text = rate.map_or_else(|| "–".to_owned(), |rate| format!("{rate:.0}"));
                    let graph = Graph {
                        times: frames.times.iter().copied().collect(),
                        color,
                    };
                    let number = Text::new(format!("{text} fps"))
                        .style(Theme::mono(Theme::small(color)))
                        .max_lines(Some(1));
                    let row = Row::new([
                        drawing(Size::new(60.0, 16.0), graph, draw),
                        SizedBox::new().width(60.0).child(number).into(),
                    ])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(8.0);
                    let shown = Container::new()
                        .padding(EdgeInsets::symmetric(8.0, 6.0))
                        .decoration(
                            BoxDecoration::new()
                                .color(theme.card)
                                .border(Border::new(1.0, theme.border))
                                .border_radius(BorderRadius::circular(theme.radius)),
                        )
                        .child(row);
                    ExcludeSemantics::new(shown).into()
                });
                meter.into()
            },
        )
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
