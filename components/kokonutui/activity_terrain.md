# Activity terrain

The activity of a year as a landscape of columns that can be turned.

```sh
cargo incular add kokonutui/activity_terrain
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme, toggle_group

## Usage

```rust
use crate::ui::{drawing::scatter, kokonutui::activity_terrain::ActivityTerrain};
use incular::prelude::*;

pub fn preview() -> Widget {
    // More in the middle of the week and of the year.
    let days = (0..26 * 7_u16).map(|day| {
        let busy = [3, 9, 11, 10, 8, 5, 1][usize::from(day % 7)];
        let season = if (60..130).contains(&day) { 2 } else { 1 };
        let some = scatter(day * 7 + 3);
        if some < 0.25 {
            0
        } else if some < 0.6 {
            busy * season / 2
        } else {
            busy * season
        }
    });
    let terrain = ActivityTerrain::new("Commits", days);
    SizedBox::new().width(430.0).child(terrain).into()
}
```

## ui/kokonutui/activity_terrain.rs

```rust
//! The activity of a year as a landscape of columns that can be turned.

use super::super::{
    drawing::filling,
    letters::position,
    motion::glide,
    theme::{Theme, hex, mix},
    toggle_group::{ToggleGroup, ToggleItem},
};
use incular::{prelude::*, rendering::FillRule, widgets::HitTestBehavior};
use std::{rc::Rc, sync::Arc, time::Duration};

/// Drag it to turn it, or lay it flat to read it as a map.
#[derive(Clone, Debug)]
pub struct ActivityTerrain {
    title: String,
    days: Rc<[u16]>,
    color: Color,
    height: f32,
}

struct Local {
    flat: Signal<Option<bool>>,
    turn: Signal<f32>,
}

/// How the landscape is looked at.
#[derive(Clone, PartialEq)]
struct View {
    days: Rc<[u16]>,
    color: Color,
    low: Color,
    /// 0 for a map, 1 for a landscape.
    raised: f32,
    turn: f32,
}

impl ActivityTerrain {
    /// `days` are counts, the oldest first, in weeks of seven.
    #[must_use]
    pub fn new(title: impl Into<String>, days: impl IntoIterator<Item = u16>) -> Self {
        Self {
            title: title.into(),
            days: days.into_iter().collect(),
            color: hex(0x0022_c55e),
            height: 230.0,
        }
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let flat = local.flat.get() == Some(true);
        let turn = if flat { 0.0 } else { local.turn.get() };
        let goal = Offset::new(if flat { 0.0 } else { 1.0 }, turn);
        let (days, color, low) = (self.days.clone(), self.color, theme.muted);
        let quick = Duration::from_millis(if flat { 500 } else { 120 });
        let view = glide(goal, goal, quick, move |at: Offset| {
            let view = View {
                days: days.clone(),
                color,
                low,
                raised: at.x,
                turn: at.y,
            };
            filling(view, draw)
        });
        let total: u32 = self.days.iter().copied().map(u32::from).sum();
        let view = Semantics::new(view)
            .role(SemanticRole::Image)
            .label(format!(
                "{}: {total} in {} days",
                self.title,
                self.days.len()
            ));
        let drag = local.turn.clone();
        let view = GestureDetector::new(view)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_update(move |event| {
                drag.update(|turn| *turn = event.delta.x.mul_add(0.006, *turn).clamp(-0.6, 0.6));
            });
        let title = Column::new([
            Text::new(self.title.clone()).style(Theme::label(theme.foreground)),
            Text::new(format!("{total} in all")).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let choice = [
            ToggleItem::new(false, "Terrain"),
            ToggleItem::new(true, "Map"),
        ];
        let choice = ToggleGroup::single("View", local.flat.clone(), choice);
        let head = Row::new([Widget::from(Expanded::new(title)), choice.into()]);
        let view = SizedBox::new().height(self.height).child(view);
        Column::new([Widget::from(head), view.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    }
}

fn draw(view: &View, canvas: &mut Canvas, size: Size) {
    let weeks = position(view.days.len().div_ceil(7).max(1));
    let most = f32::from(view.days.iter().copied().max().unwrap_or(1).max(1));
    // A map is seen from above, a landscape from a corner.
    let angle = view.raised.mul_add(0.5 + view.turn, 0.0);
    let tilt = view.raised.mul_add(-0.5, 1.0);
    let (sin, cos) = angle.sin_cos();
    // As large as fits, with room for the highest column.
    let across = weeks.mul_add(cos.abs(), 7.0 * sin.abs());
    let deep = weeks.mul_add(sin.abs(), 7.0 * cos.abs()) * tilt;
    let peak = view.raised * 7.0;
    let cell = (size.width / across).min(size.height / (deep + peak));
    let origin = Offset::new(
        size.width / 2.0,
        (peak * 0.5).mul_add(cell, size.height / 2.0),
    );
    let place = |x: f32, y: f32, up: f32| {
        let (x, y) = (x - weeks / 2.0, y - 3.5);
        Offset::new(
            x.mul_add(cos, -y * sin).mul_add(cell, origin.x),
            (x.mul_add(sin, y * cos).mul_add(tilt, -up)).mul_add(cell, origin.y),
        )
    };
    let face = |canvas: &mut Canvas, corners: &[Offset], color: Color| {
        let mut path = Path::builder();
        path.add_polygon(corners, true);
        canvas.draw_path(
            Arc::new(path.build()),
            &Paint::new().color(color),
            FillRule::NonZero,
        );
    };
    let mut cells: Vec<(f32, f32, u16)> = Vec::with_capacity(view.days.len());
    cells.extend(
        view.days
            .iter()
            .enumerate()
            .map(|(index, count)| (position(index / 7), position(index % 7), *count)),
    );
    // The far ones first.
    let far = |cell: &(f32, f32, u16)| cell.0.mul_add(sin, cell.1 * cos);
    cells.sort_by(|a, b| far(a).total_cmp(&far(b)));
    for (week, day, count) in cells {
        let share = f32::from(count) / most;
        let up = if count == 0 {
            0.12
        } else {
            share.mul_add(6.4, 0.4)
        } * view.raised;
        let level = [(0.0, 0_u8), (0.25, 35), (0.5, 60), (0.75, 80), (1.0, 100)];
        let level = level.iter().find(|(top, _)| share <= *top);
        let top = mix(view.low, view.color, level.map_or(100, |(_, part)| *part));
        let (left, right) = (week + 0.08, week + 0.92);
        let (back, front) = (day + 0.08, day + 0.92);
        if view.raised > 0.0 {
            let side = |x: f32| {
                [
                    place(x, back, up),
                    place(x, front, up),
                    place(x, front, 0.0),
                    place(x, back, 0.0),
                ]
            };
            let seen = if sin < 0.0 { left } else { right };
            face(canvas, &side(seen), mix(top, Color::BLACK, 32));
            let near = [
                place(left, front, up),
                place(right, front, up),
                place(right, front, 0.0),
                place(left, front, 0.0),
            ];
            face(canvas, &near, mix(top, Color::BLACK, 16));
        }
        let lid = [
            place(left, back, up),
            place(right, back, up),
            place(right, front, up),
            place(left, front, up),
        ];
        face(canvas, &lid, top);
    }
}

impl From<ActivityTerrain> for Widget {
    fn from(value: ActivityTerrain) -> Self {
        let local = || Local {
            flat: Signal::new(Some(false)),
            turn: Signal::new(0.0),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
