# Series drop

A line chart that series are dropped into, to compare them.

```sh
cargo incular add smoothui/series_drop
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pointer, pressable, theme

## Usage

```rust
use crate::ui::{
    smoothui::series_drop::{Series, SeriesDrop},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let series = [
        ("Oak", 0x25_63_eb, 3.1, 0.30, 0.9),
        ("Pine", 0xd9_77_06, 1.4, 0.45, 2.1),
        ("Birch", 0x05_96_69, 2.2, 0.15, 4.0),
        ("Teak", 0xdb_27_77, 4.0, -0.05, 5.2),
    ];
    let series = series.map(|(name, color, start, slope, wave)| {
        let values = (0..24_u8).map(move |day| {
            let day = f32::from(day);
            let quick = day.mul_add(1.9, wave).sin();
            let swing = quick.mul_add(0.5, day.mul_add(0.7, wave).sin());
            swing.mul_add(0.7, day.mul_add(slope, start)).max(0.0)
        });
        Series::new(name, hex(color), values)
    });
    let chart = SeriesDrop::new("Price of wood", series, Signal::new(vec![0, 2]));
    SizedBox::new().width(400.0).child(chart).into()
}
```

## ui/smoothui/series_drop.rs

```rust
//! A line chart that series are dropped into, to compare them.

use super::super::{
    drawing::{behind, dashes, fade, filling, stroke},
    letters::{position, run},
    motion::glide,
    pointer::following,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
    widgets::{DragDropContext, DragTarget, Draggable, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

const HEIGHT: f32 = 160.0;

/// A line, in a colour that differs from those of the others.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub name: String,
    pub color: Color,
    pub values: Vec<f32>,
}

impl Series {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        color: Color,
        values: impl IntoIterator<Item = f32>,
    ) -> Self {
        Self {
            name: name.into(),
            color,
            values: values.into_iter().collect(),
        }
    }
}

/// Drag a name into the chart or press it. Those shown are a signal you own,
/// as places counted from 0. It is as wide as its parent.
#[derive(Clone)]
pub struct SeriesDrop {
    title: String,
    series: Rc<[Series]>,
    shown: Signal<Vec<usize>>,
}

/// The least and the most of all values.
type Range = (f32, f32);

impl SeriesDrop {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        series: impl IntoIterator<Item = Series>,
        shown: Signal<Vec<usize>>,
    ) -> Self {
        Self {
            title: title.into(),
            series: series.into_iter().collect(),
            shown,
        }
    }

    fn range(&self) -> Range {
        let values = self.series.iter().flat_map(|one| &one.values);
        let (low, high) = values.fold((0.0_f32, 0.0_f32), |(low, high), value| {
            (low.min(*value), high.max(*value))
        });
        (low, high.max(low + 1.0))
    }

    fn count(&self) -> usize {
        let counts = self.series.iter().map(|one| one.values.len());
        counts.max().unwrap_or(0).max(2)
    }

    /// The lines, and what lies at the pointer.
    fn plot(&self, theme: &Theme, wide: f32) -> Widget {
        let (own, theme) = (self.clone(), *theme);
        let (range, count) = (self.range(), self.count());
        following(move |at| {
            let shown = own.shown.get();
            let lines = shown.iter().filter_map(|index| {
                let one = own.series.get(*index)?;
                let (values, color): (Rc<[f32]>, _) =
                    (one.values.iter().copied().collect(), one.color);
                let line = run(1.0, Duration::from_millis(400), move |grown| {
                    let value = (values.clone(), color, grown, range, count);
                    filling(
                        value,
                        |(values, color, grown, range, count), canvas, size| {
                            let points = points(values, size, *range, *count);
                            line(&points, *color, *grown, canvas);
                        },
                    )
                });
                let line = KeyedSubtree::new(ValueKey::new(*index), line);
                Some(Widget::from(Positioned::fill(line)))
            });
            let mut layers: Vec<Widget> = lines.collect();
            if shown.is_empty() {
                let hint = Text::new("Drop a name here").style(Theme::text(theme.muted_foreground));
                layers.push(Positioned::fill(Center::new(hint)).into());
            }
            if let Some(at) = at.filter(|_| !shown.is_empty()) {
                layers.push(own.sample(&theme, &shown, at.x, wide));
            }
            let plot = SizedBox::new()
                .width(wide)
                .height(HEIGHT)
                .child(Stack::new(layers));
            behind(plot, theme.border, |border, canvas, size| {
                for part in 1..=4_u8 {
                    let y = f32::from(part) / 5.0 * size.height;
                    let ends = [Offset::new(0.0, y), Offset::new(size.width, y)];
                    canvas.draw_line(ends[0], ends[1], &stroke(*border, 1.0));
                }
            })
        })
    }

    /// The values of all lines near `x`.
    fn sample(&self, theme: &Theme, shown: &[usize], x: f32, wide: f32) -> Widget {
        let count = self.count();
        let share = (x / wide.max(1.0)).clamp(0.0, 1.0) * position(count - 1);
        let near = (0..count).find(|index| position(*index) + 0.5 >= share);
        let near = near.unwrap_or(0);
        let own = shown.iter().filter_map(|index| {
            let one = self.series.get(*index)?;
            Some((one, *one.values.get(near)?))
        });
        let own: Vec<(&Series, f32)> = own.collect();
        let (low, high) = self.range();
        let middle = position(near) / position(count - 1);
        let dots: Vec<(f32, Color)> = own
            .iter()
            .map(|(one, value)| ((value - low) / (high - low), one.color))
            .collect();
        let value = (middle, dots, theme.muted_foreground, theme.card);
        let marks = filling(value, |(middle, dots, quiet, card), canvas, size| {
            let x = middle * size.width;
            let line = [Offset::new(x, 0.0), Offset::new(x, size.height)];
            for [from, to] in dashes(&line, 3.0, 4.0) {
                canvas.draw_line(from, to, &stroke(fade(*quiet, 0.7), 1.0));
            }
            for (high, color) in dots {
                let at = Offset::new(x, level(*high, size));
                canvas.draw_circle(at, 6.0, &Paint::new().color(*card));
                canvas.draw_circle(at, 4.0, &Paint::new().color(*color));
            }
        });
        let rows = own.iter().map(|(one, value)| {
            let dot = dot(one.color, 8.0);
            let name = Text::new(one.name.clone()).style(Theme::small(theme.popover_foreground));
            let value = Text::new(format!("{value:.1}"))
                .style(Theme::mono(Theme::small(theme.popover_foreground)));
            Row::new([dot, name.into(), value.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0)
        });
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let card = Container::new()
            .padding(EdgeInsets::symmetric(8.0, 6.0))
            .decoration(theme.popover_decoration())
            .child(rows);
        let place = Positioned::new(IgnorePointer::new(card)).top(4.0);
        let place = if middle < 0.5 {
            place.left(middle.mul_add(wide, 12.0))
        } else {
            place.right((1.0 - middle).mul_add(wide, 12.0))
        };
        Positioned::fill(Stack::new([
            Widget::from(Positioned::fill(marks)),
            place.into(),
        ]))
        .into()
    }

    fn chip(&self, index: usize, on: bool, drag: &DragDropContext<usize>, theme: &Theme) -> Widget {
        let one = self.series[index].clone();
        let shown = self.shown.clone();
        let look = {
            let one = one.clone();
            move |theme: &Theme, hovered: bool| chip(theme, &one, on, hovered)
        };
        let lifted = look(theme, true);
        let own = Pressable::new(one.name, move |theme, state| look(theme, state.hovered))
            .radius(16.0)
            .semantics(move |semantics| semantics.toggled(on))
            .on_press(move || {
                shown.update(|shown| {
                    if on {
                        shown.retain(|place| *place != index);
                    } else {
                        shown.push(index);
                    }
                });
            });
        let own = Widget::from(own);
        Draggable::new(drag.clone(), index, own.clone())
            .feedback_widget(lifted)
            .child_when_dragging(Opacity::new(0.4, own))
            .into()
    }

    fn build(&self, drag: &DragDropContext<usize>, theme: &Theme) -> Widget {
        let shown = self.shown.get();
        let (own, look) = (self.clone(), *theme);
        let plot = Widget::from(LayoutBuilder::new(move |_, room| {
            own.plot(&look, room.max_width())
        }));
        let own = self.shown.clone();
        let target = DragTarget::builder(drag.clone(), move |coming, _| {
            let over = if coming.is_empty() { 0.0 } else { 1.0 };
            let (plot, color) = (plot.clone(), look.primary);
            glide(over, over, Duration::from_millis(120), move |over: f32| {
                Container::new()
                    .decoration(
                        BoxDecoration::new()
                            .color(fade(color, over * 0.08))
                            .border_radius(BorderRadius::circular(8.0)),
                    )
                    .child(plot.clone())
                    .into()
            })
        })
        .on_drop(move |index| {
            own.update(|shown| {
                if !shown.contains(&index) {
                    shown.push(index);
                }
            });
        });
        let chips = (0..self.series.len())
            .map(|index| self.chip(index, shown.contains(&index), drag, theme));
        let title = Text::new(self.title.clone())
            .style(Theme::label(theme.card_foreground).font_weight(FontWeight::W600));
        let parts = Column::new([
            Widget::from(title),
            target.into(),
            Wrap::new(chips).spacing(8.0).run_spacing(8.0).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(14.0);
        Container::new()
            .padding(EdgeInsets::all(18.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(parts)
            .into()
    }
}

/// How far down the height `share` is, from 0 to 1.
fn level(share: f32, size: Size) -> f32 {
    (size.height - 20.0).mul_add(1.0 - share, 10.0)
}

fn points(values: &[f32], size: Size, (low, high): Range, count: usize) -> Vec<Offset> {
    let last = position(count - 1);
    let points = values.iter().enumerate().map(|(index, value)| {
        let x = position(index) / last * size.width;
        Offset::new(x, level((value - low) / (high - low), size))
    });
    points.collect()
}

/// The first part of a line, `grown` from 0 to 1.
fn line(points: &[Offset], color: Color, grown: f32, canvas: &mut Canvas) {
    let shown = position(points.len().saturating_sub(1)) * grown;
    let mut path = PathBuilder::default();
    let Some(first) = points.first() else { return };
    path.move_to(*first);
    for (index, pair) in points.windows(2).enumerate() {
        let share = (shown - position(index)).clamp(0.0, 1.0);
        if let ([from, to], true) = (pair, share > 0.0) {
            path.line_to(Offset::new(
                (to.x - from.x).mul_add(share, from.x),
                (to.y - from.y).mul_add(share, from.y),
            ));
        }
    }
    canvas.draw_path(path.build().into(), &stroke(color, 2.0), FillRule::NonZero);
}

fn dot(color: Color, size: f32) -> Widget {
    Container::new()
        .width(size)
        .height(size)
        .decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(size / 2.0)),
        )
        .into()
}

fn chip(theme: &Theme, one: &Series, on: bool, hovered: bool) -> Widget {
    let (back, edge) = match (on, hovered) {
        (true, _) => (theme.accent, one.color),
        (false, true) => (theme.muted, theme.input),
        (false, false) => (theme.background, theme.input),
    };
    let row = Row::new([
        dot(one.color, 10.0),
        Text::new(one.name.clone())
            .style(Theme::label(theme.foreground))
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0);
    Container::new()
        .padding(EdgeInsets::symmetric(12.0, 6.0))
        .decoration(
            BoxDecoration::new()
                .color(back)
                .border(Border::new(1.0, edge))
                .border_radius(BorderRadius::circular(16.0)),
        )
        .child(row)
        .into()
}

impl From<SeriesDrop> for Widget {
    fn from(value: SeriesDrop) -> Self {
        Self::with_mounted_value(DragDropContext::new, move |drag, context| {
            value.build(drag, &Theme::of(context))
        })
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
