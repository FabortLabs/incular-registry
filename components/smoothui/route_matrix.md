# Route matrix

Which part of the work goes to which place, for some ways to share it.

```sh
cargo incular add smoothui/route_matrix
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::smoothui::route_matrix::{RouteMatrix, Strategy};
use incular::prelude::*;

pub fn preview() -> Widget {
    let strategy = |name: &str, cost: &str, shares: [u8; 3]| Strategy {
        name: name.into(),
        cost: cost.into(),
        shares: shares.to_vec(),
    };
    let strategies = [
        strategy("Cheap", "$0.004", [82, 18, 0]),
        strategy("Balanced", "$0.021", [45, 40, 15]),
        strategy("Best", "$0.094", [0, 25, 75]),
    ];
    let places = ["Small", "Medium", "Large"];
    let matrix = RouteMatrix::new("Which model", places, strategies, Signal::new(1));
    SizedBox::new().width(400.0).child(matrix).into()
}
```

## ui/smoothui/route_matrix.rs

```rust
//! Which part of the work goes to which place, for some ways to share it.

use super::super::{
    drawing::{drawing, fade, stroke},
    letters::position,
    motion::{Looping, glide},
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    rendering::{FillRule, PathBuilder},
};
use std::{rc::Rc, time::Duration};

/// A way to share the work.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Strategy {
    pub name: String,
    /// What one run costs then, as you write it.
    pub cost: String,
    /// How much goes to each place, in percent, in the order of the places.
    pub shares: Vec<u8>,
}

/// The chosen strategy is a signal you own, counted from 0. It is as wide as
/// its parent.
#[derive(Clone)]
pub struct RouteMatrix {
    title: String,
    places: Rc<[String]>,
    strategies: Rc<[Strategy]>,
    chosen: Signal<usize>,
}

const SIZE: Size = Size {
    width: 230.0,
    height: 120.0,
};

impl RouteMatrix {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        places: impl IntoIterator<Item = impl Into<String>>,
        strategies: impl IntoIterator<Item = Strategy>,
        chosen: Signal<usize>,
    ) -> Self {
        Self {
            title: title.into(),
            places: places.into_iter().map(Into::into).collect(),
            strategies: strategies.into_iter().collect(),
            chosen,
        }
    }

    fn tabs(&self, chosen: usize) -> Widget {
        let choices = self.strategies.iter().enumerate().map(|(index, strategy)| {
            let (name, signal) = (strategy.name.clone(), self.chosen.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |on| tab(&name, on)),
                on_select: Rc::new(move || {
                    signal.set(index);
                }),
            }
        });
        let row = |controls: Vec<Widget>| Wrap::new(controls).spacing(2.0).into();
        let group = RovingGroup::new(Direction::Horizontal, choices, Some(chosen), row);
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label("Strategy")
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    /// The route to place `index`, which carries `share` percent.
    fn route(&self, index: usize, share: u8) -> Widget {
        let last = self.places.len().saturating_sub(1);
        let end = if last == 0 {
            SIZE.height / 2.0
        } else {
            (SIZE.height - 24.0).mul_add(position(index) / position(last), 12.0)
        };
        let color = hue(index);
        let share = f32::from(share.min(100)) / 100.0;
        glide(
            share,
            share,
            Duration::from_millis(270),
            move |share: f32| {
                if share < 0.005 {
                    return route(end, share, color, None);
                }
                // The more goes there, the faster it goes.
                let period = Duration::from_millis(1_250).mul_f32(share.mul_add(-0.9, 1.9));
                Looping::new(period, move |phase| route(end, share, color, Some(phase)))
                    .still(0.6)
                    .into()
            },
        )
    }

    fn build(&self, theme: &Theme) -> Widget {
        let chosen = self.chosen.get();
        let Some(strategy) = self.strategies.get(chosen) else {
            return SizedBox::shrink().into();
        };
        let share = |index: usize| strategy.shares.get(index).copied().unwrap_or(0);
        let title = Text::new(self.title.clone())
            .style(Theme::label(theme.card_foreground).font_weight(FontWeight::W600));
        let head = Wrap::new([title.into(), self.tabs(chosen)])
            .alignment(WrapAlignment::SpaceBetween)
            .cross_axis_alignment(WrapCrossAlignment::Center)
            .spacing(8.0)
            .run_spacing(8.0);
        let cost = Text::new(strategy.cost.clone()).style(
            Theme::text(theme.card_foreground)
                .font_size(24.0)
                .line_height(Some(1.2)),
        );
        let cost = Semantics::new(cost).live_region(true);
        let routes = (0..self.places.len()).map(|index| self.route(index, share(index)));
        let routes = SizedBox::new()
            .width(SIZE.width)
            .height(SIZE.height)
            .child(Stack::new(routes));
        let lines = self.places.iter().enumerate().map(|(index, name)| {
            let name = Text::new(name.clone())
                .style(Theme::small(theme.card_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let share = Text::new(format!("{} %", share(index)))
                .style(Theme::small(theme.muted_foreground));
            let row = Row::new([Widget::from(Expanded::new(name)), share.into()]).spacing(8.0);
            SizedBox::new().height(24.0).child(row)
        });
        let lines = Column::new(lines).main_axis_alignment(if self.places.len() > 1 {
            MainAxisAlignment::SpaceBetween
        } else {
            MainAxisAlignment::Center
        });
        let lines = SizedBox::new().height(SIZE.height).child(lines);
        let map = Row::new([Widget::from(routes), Expanded::new(lines).into()]).spacing(8.0);
        let about =
            Text::new("Estimated cost of a run").style(Theme::small(theme.muted_foreground));
        let parts = Column::new([
            Widget::from(head),
            SizedBox::new().height(8.0).into(),
            about.into(),
            cost.into(),
            SizedBox::new().height(8.0).into(),
            map.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .padding(EdgeInsets::all(16.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(parts)
            .into()
    }
}

const fn hue(index: usize) -> u32 {
    [0x25_63_eb, 0xdb_27_77, 0x05_96_69, 0xd9_77_06][index % 4]
}

/// The bend from the start of all routes to the height of its end.
fn route(end: f32, share: f32, color: u32, phase: Option<f32>) -> Widget {
    let value = (end, share, color, phase);
    drawing(SIZE, value, |&(end, share, color, phase), canvas, size| {
        let color = hex(color);
        let middle = size.height / 2.0;
        let (start, bend, flat) = (Offset::new(8.0, middle), 70.0, 160.0);
        let half = f32::midpoint(bend, flat);
        let mut path = PathBuilder::default();
        path.move_to(start)
            .line_to(Offset::new(bend, middle))
            .cubic_to(
                Offset::new(half, middle),
                Offset::new(half, end),
                Offset::new(flat, end),
            )
            .line_to(Offset::new(size.width - 8.0, end));
        let strength = if share < 0.005 { 0.2 } else { 0.85 };
        let line = stroke(fade(color, strength), share.mul_add(3.0, 1.0));
        canvas.draw_path(path.build().into(), &line, FillRule::NonZero);
        let dot = Paint::new().color(color);
        canvas.draw_circle(Offset::new(size.width - 6.0, end), 4.0, &dot);
        if let Some(phase) = phase {
            let x = (size.width - 16.0).mul_add(phase, start.x);
            let along = ((x - bend) / (flat - bend)).clamp(0.0, 1.0);
            // The bend is nearly this curve, which is flat at both ends.
            let along = along * along * 2.0_f32.mul_add(-along, 3.0);
            let y = (end - middle).mul_add(along, middle);
            canvas.draw_circle(Offset::new(x, y), 3.5, &dot);
        }
        canvas.draw_circle(start, 4.0, &dot);
    })
}

fn tab(name: &str, on: bool) -> Pressable {
    let text = name.to_string();
    Pressable::new(name, move |theme, state| {
        let (back, ink) = if on {
            (theme.accent, theme.accent_foreground)
        } else if state.hovered {
            (theme.muted, theme.foreground)
        } else {
            (Color::TRANSPARENT, theme.muted_foreground)
        };
        Container::new()
            .padding(EdgeInsets::symmetric(10.0, 5.0))
            .decoration(
                BoxDecoration::new()
                    .color(back)
                    .border_radius(BorderRadius::circular(14.0)),
            )
            .child(Text::new(text.clone()).style(Theme::small(ink)))
            .into()
    })
    .radius(14.0)
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(on))
}

impl From<RouteMatrix> for Widget {
    fn from(value: RouteMatrix) -> Self {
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
