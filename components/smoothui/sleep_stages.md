# Sleep stages

A night on a line of time: awake, light, deep and dreaming.

```sh
cargo incular add smoothui/sleep_stages
```

- Works with incular 0.1.6
- Also adds: drawing, letters, pressable, theme

## Usage

```rust
use crate::ui::smoothui::sleep_stages::{SleepStages, Stage};
use incular::prelude::*;

pub fn preview() -> Widget {
    SleepStages::new(
        "Last night",
        (22, 48),
        [
            (Stage::Awake, 14),
            (Stage::Light, 38),
            (Stage::Deep, 62),
            (Stage::Light, 30),
            (Stage::Dreaming, 18),
            (Stage::Light, 52),
            (Stage::Deep, 46),
            (Stage::Awake, 6),
            (Stage::Light, 34),
            (Stage::Dreaming, 41),
            (Stage::Light, 58),
            (Stage::Dreaming, 55),
            (Stage::Awake, 9),
        ],
    )
    .into()
}
```

## ui/smoothui/sleep_stages.rs

```rust
//! A night on a line of time: awake, light, deep and dreaming.

use super::super::{
    drawing::{fade, filling, stroke},
    letters::position,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    painting::CornerRadii,
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Awake,
    Dreaming,
    Light,
    Deep,
}

impl Stage {
    const ALL: [Self; 4] = [Self::Awake, Self::Dreaming, Self::Light, Self::Deep];

    const fn name(self) -> &'static str {
        match self {
            Self::Awake => "Awake",
            Self::Dreaming => "Dreaming",
            Self::Light => "Light",
            Self::Deep => "Deep",
        }
    }

    const fn row(self) -> usize {
        match self {
            Self::Awake => 0,
            Self::Dreaming => 1,
            Self::Light => 2,
            Self::Deep => 3,
        }
    }

    const fn color(self) -> Color {
        match self {
            Self::Awake => hex(0x00f9_7316),
            Self::Dreaming => hex(0x0006_b6d4),
            Self::Light => hex(0x003b_82f6),
            Self::Deep => hex(0x0063_66f1),
        }
    }
}

/// Point at it, or use the arrow keys, to read a moment.
#[derive(Clone)]
pub struct SleepStages {
    label: String,
    /// Minutes since midnight.
    start: u16,
    stages: Rc<[(Stage, u16)]>,
}

const ROW: f32 = 34.0;
const NAMES: f32 = 76.0;

fn clock(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

fn length(minutes: u16) -> String {
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

impl SleepStages {
    /// The night starts at `hour` and `minute`, and each stage takes so many
    /// minutes.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        (hour, minute): (u16, u16),
        stages: impl IntoIterator<Item = (Stage, u16)>,
    ) -> Self {
        Self {
            label: label.into(),
            start: hour * 60 + minute,
            stages: stages.into_iter().collect(),
        }
    }

    fn total(&self) -> u16 {
        self.stages.iter().map(|(_, minutes)| minutes).sum()
    }

    /// When a part starts, in minutes after the start.
    fn begin(&self, index: usize) -> u16 {
        self.stages[..index]
            .iter()
            .map(|(_, minutes)| minutes)
            .sum()
    }

    /// What is written above: the part that is pointed at, or the whole night.
    fn said(&self, at: Option<usize>) -> (String, String) {
        let part = at.and_then(|at| Some((at, self.stages.get(at)?)));
        part.map_or_else(
            || {
                let awake = |stage: &Stage| *stage != Stage::Awake;
                let asleep = self.stages.iter().filter(|(stage, _)| awake(stage));
                let asleep = asleep.map(|(_, minutes)| minutes).sum();
                (length(asleep), "asleep".to_owned())
            },
            |(index, (stage, minutes))| {
                let from = self.start + self.begin(index);
                let time = format!("{} to {}", clock(from), clock(from + minutes));
                (format!("{}, {}", stage.name(), length(*minutes)), time)
            },
        )
    }

    fn build(&self, at: &Signal<Option<usize>>, theme: &Theme) -> Widget {
        let shown = at.get();
        let (big, small) = self.said(shown);
        let value = format!("{big}, {small}");
        let head = Row::new([
            Text::new(big).style(Theme::title(theme.foreground)),
            Text::new(small).style(Theme::text(theme.muted_foreground)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::End)
        .spacing(8.0);
        let names = Stage::ALL.map(|stage| {
            let name = Text::new(stage.name()).style(Theme::small(theme.muted_foreground));
            let name = Align::new(Alignment::CENTER_LEFT, name);
            SizedBox::new().height(ROW).width(NAMES).child(name)
        });
        let names = Column::new(names).main_axis_size(MainAxisSize::Min);
        let night = Night {
            stages: self.stages.clone(),
            shown,
            line: theme.border,
        };
        let night = SizedBox::new()
            .height(ROW * 4.0)
            .child(filling(night, draw));
        let own = self.clone();
        let (moved, left) = (at.clone(), at.clone());
        let night = LayoutBuilder::new(move |_, room| {
            let (own, moved, left) = (own.clone(), moved.clone(), left.clone());
            let wide = room.max_width();
            let find = Rc::new(move |x: f32| {
                let minute = x / wide * f32::from(own.total());
                let index = (0..own.stages.len()).rev();
                let index = index.map(|index| (index, f32::from(own.begin(index))));
                moved.set(
                    index
                        .filter(|(_, begin)| *begin <= minute.max(0.0))
                        .map(|(index, _)| index)
                        .next(),
                );
            });
            let drag = find.clone();
            let touch = GestureDetector::new(night.clone())
                .behavior(HitTestBehavior::Opaque)
                .exclude_from_semantics(true)
                .on_horizontal_drag_update(move |event| drag(event.local_position.x));
            MouseRegion::new(touch)
                .on_hover(move |event| find(event.local_position.x))
                .on_exit(move |_| {
                    left.set(None);
                })
                .into()
        });
        let chart = Row::new([Widget::from(names), Expanded::new(night).into()]);
        let time = |minutes: u16| {
            let time = Text::new(clock(minutes));
            time.style(Theme::small(theme.muted_foreground))
        };
        let middle = self.start + self.total() / 2;
        let times = [self.start, middle, self.start + self.total()].map(time);
        let times = Row::new(times).main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let times = Padding::new(EdgeInsets::only(NAMES, 0.0, 0.0, 0.0), times);
        let all = Column::new([Widget::from(head), chart.into(), times.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let all = Widget::from(ExcludeSemantics::new(all));
        let (keys, last) = (at.clone(), self.stages.len().saturating_sub(1));
        Pressable::new(self.label.clone(), move |_, _| all.clone())
            .radius(theme.radius)
            .semantics(move |semantics| semantics.role(SemanticRole::Image).value(value.clone()))
            .on_key(move |event| {
                let to = match (event.code, shown) {
                    (Code::ArrowRight, at) => Some(at.map_or(0, |at| (at + 1).min(last))),
                    (Code::ArrowLeft, at) => Some(at.map_or(last, |at| at.saturating_sub(1))),
                    (Code::Escape, Some(_)) => None,
                    _ => return false,
                };
                keys.set(to);
                true
            })
            .into()
    }
}

#[derive(PartialEq)]
struct Night {
    stages: Rc<[(Stage, u16)]>,
    shown: Option<usize>,
    line: Color,
}

fn draw(night: &Night, canvas: &mut Canvas, size: Size) {
    for row in 1..4_u8 {
        let y = f32::from(row) * ROW;
        let line = stroke(fade(night.line, 0.7), 1.0);
        canvas.draw_line(Offset::new(0.0, y), Offset::new(size.width, y), &line);
    }
    let total: f32 = night
        .stages
        .iter()
        .map(|(_, minutes)| f32::from(*minutes))
        .sum();
    let unit = size.width / total.max(1.0);
    let (mut x, mut before) = (0.0, None);
    for (index, (stage, minutes)) in night.stages.iter().enumerate() {
        let wide = f32::from(*minutes) * unit;
        let light = if night.shown.is_none_or(|shown| shown == index) {
            1.0
        } else {
            0.3
        };
        let middle = position(stage.row()).mul_add(ROW, ROW / 2.0);
        if let Some(before) = before {
            let line = stroke(fade(night.line, 1.0), 1.5);
            canvas.draw_line(Offset::new(x, before), Offset::new(x, middle), &line);
        }
        let bar = Rect::from_origin_size(
            Offset::new(x, middle - 9.0),
            Size::new((wide - 1.0).max(1.0), 18.0),
        );
        let corners = CornerRadii::uniform(4.0_f32.min(wide / 2.0));
        let paint = Paint::new().color(fade(stage.color(), light));
        canvas.draw_rrect(RRect::new(bar, corners), &paint);
        before = Some(middle);
        x += wide;
    }
}

impl From<SleepStages> for Widget {
    fn from(value: SleepStages) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |at, context| value.build(at, &Theme::of(context)),
        )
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
