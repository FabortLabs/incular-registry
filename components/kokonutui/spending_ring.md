# Spending ring

Where the money went: a ring whose parts are also a list.

```sh
cargo incular add kokonutui/spending_ring
```

- Works with incular 0.1.6
- Also adds: drawing, kokonutui/amount_pad, letters, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::spending_ring::SpendingRing;
use incular::prelude::*;

pub fn preview() -> Widget {
    let ring = SpendingRing::new(
        "November",
        [
            ("Rent", 92_000),
            ("Food", 41_250),
            ("Travel", 23_800),
            ("Books", 8_600),
            ("Other", 12_340),
        ],
    );
    SizedBox::new().width(300.0).child(ring).into()
}
```

## ui/kokonutui/spending_ring.rs

```rust
//! Where the money went: a ring whose parts are also a list.

use super::super::{
    drawing::{center, drawing, square},
    letters::run,
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use super::amount_pad::priced;
use incular::{
    prelude::*,
    rendering::{FillRule, Stroke},
};
use std::{f32::consts::TAU, rc::Rc, sync::Arc, time::Duration};

/// The colours of the parts, in order.
const COLORS: [Color; 6] = [
    hex(0x002a_78d6),
    hex(0x00eb_6834),
    hex(0x001b_af7a),
    hex(0x00ed_a100),
    hex(0x00e8_7ba4),
    hex(0x0000_8300),
];

/// Point at a part, or press it in the list, to read it in the middle.
#[derive(Clone, Debug)]
pub struct SpendingRing {
    title: String,
    parts: Rc<[(String, u64)]>,
}

impl SpendingRing {
    /// `parts` are names with an amount in cents, at most six.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        parts: impl IntoIterator<Item = (impl Into<String>, u64)>,
    ) -> Self {
        let parts = parts.into_iter().take(COLORS.len());
        Self {
            title: title.into(),
            parts: parts.map(|(name, cents)| (name.into(), cents)).collect(),
        }
    }

    /// From where to where each part goes, from 0 to 1.
    fn arcs(&self) -> Rc<[(f32, f32)]> {
        let total = self.parts.iter().map(|(_, cents)| *cents).sum::<u64>();
        let share = |cents: u64| {
            let whole = u16::try_from(cents * 10_000 / total.max(1)).unwrap_or(10_000);
            f32::from(whole) / 10_000.0
        };
        let ends = self.parts.iter().scan(0, |sum, (_, cents)| {
            let from = share(*sum);
            *sum += cents;
            Some((from, share(*sum)))
        });
        ends.collect()
    }

    fn line(&self, index: usize, chosen: &Signal<Option<usize>>) -> Widget {
        let on = chosen.get() == Some(index);
        let (name, cents) = self.parts[index].clone();
        let (color, choose) = (COLORS[index], chosen.clone());
        let amount = format!("${}", priced(cents));
        let said = amount.clone();
        Pressable::new(name.clone(), move |theme, state| {
            let dot = Container::new().width(10.0).height(10.0).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(3.0)),
            );
            let name = Text::new(name.clone()).style(Theme::text(theme.foreground));
            let line = Row::new([
                Widget::from(dot),
                Expanded::new(name).into(),
                Text::new(amount.clone())
                    .style(Theme::label(theme.foreground))
                    .into(),
            ])
            .spacing(10.0);
            let fill = if on || state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 6.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(line)
                .into()
        })
        .semantics(move |semantics| semantics.toggled(on).description(said.clone()))
        .on_press(move || {
            choose.set((!on).then_some(index));
        })
        .into()
    }

    fn build(&self, chosen: &Signal<Option<usize>>, theme: &Theme) -> Widget {
        const SIZE: f32 = 190.0;
        let at = chosen.get();
        let total = self.parts.iter().map(|(_, cents)| *cents).sum::<u64>();
        let (name, cents) = at
            .and_then(|at| self.parts.get(at).cloned())
            .unwrap_or_else(|| (self.title.clone(), total));
        let (arcs, faint) = (self.arcs(), theme.background);
        let ways = arcs.clone();
        let ring = run(1.0, Duration::from_millis(900), move |part| {
            let ring = Ring {
                arcs: arcs.clone(),
                chosen: at,
                shown: Curve::EaseOutCubic.transform(part),
                faint,
            };
            drawing(Size::new(SIZE, SIZE), ring, draw)
        });
        let words = Column::new([
            Text::new(name).style(Theme::small(theme.muted_foreground)),
            Text::new(format!("${}", priced(cents))).style(Theme::title(theme.foreground)),
        ])
        .main_axis_size(MainAxisSize::Min);
        let ring = Stack::new([ring, words.into()]).alignment(Alignment::CENTER);
        let (over, out) = (chosen.clone(), chosen.clone());
        let ring = MouseRegion::new(ring)
            .on_hover(move |event| {
                let (x, y) = (
                    event.local_position.x - SIZE / 2.0,
                    event.local_position.y - SIZE / 2.0,
                );
                let away = x.hypot(y) / (SIZE / 2.0);
                let turn = (y.atan2(x) / TAU + 1.25).fract();
                let part = ways
                    .iter()
                    .position(|(from, to)| (*from..*to).contains(&turn));
                over.set(part.filter(|_| (0.6..1.0).contains(&away)));
            })
            .on_exit(move |_| {
                out.set(None);
            });
        let lines = (0..self.parts.len()).map(|index| self.line(index, chosen));
        let lines = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Column::new([
            Widget::from(Center::new(ring).height_factor(1.0)),
            lines.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(16.0)
        .into()
    }
}

#[derive(PartialEq)]
struct Ring {
    arcs: Rc<[(f32, f32)]>,
    chosen: Option<usize>,
    shown: f32,
    faint: Color,
}

fn draw(ring: &Ring, canvas: &mut Canvas, size: Size) {
    let middle = center(size);
    for (index, (from, to)) in ring.arcs.iter().enumerate() {
        let quiet = ring.chosen.is_some_and(|chosen| chosen != index);
        let part = if quiet { 65 } else { 0 };
        let width = if ring.chosen == Some(index) {
            24.0
        } else {
            18.0
        };
        let box_ = square(middle, size.width.mul_add(0.5, -14.0));
        // A small gap between the parts.
        let (from, to) = (from + 0.004, to - 0.004);
        let sweep = (to - from).max(0.001) * ring.shown * TAU;
        let mut path = Path::builder();
        path.arc_to(box_, from.mul_add(ring.shown, -0.25) * TAU, sweep, true);
        let color = mix(COLORS[index], ring.faint, part);
        let line = Paint::new().color(color).stroke().stroke_settings(Stroke {
            width,
            ..Stroke::default()
        });
        canvas.draw_path(Arc::new(path.build()), &line, FillRule::NonZero);
    }
}

impl From<SpendingRing> for Widget {
    fn from(value: SpendingRing) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |chosen, context| value.build(chosen, &Theme::of(context)),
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
