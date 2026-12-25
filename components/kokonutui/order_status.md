# Order status

A delivery on its way: a courier moves along a map to the door.

```sh
cargo incular add kokonutui/order_status
```

- Works with incular 0.1.6
- Also adds: card, drawing, motion, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    kokonutui::order_status::OrderStatus,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(2_u8),
        |step, _| {
            let done = step.get();
            let next = step.clone();
            let status = OrderStatus::new(
                "Corner Café",
                "12 Mill Lane",
                f32::from(done) / 5.0,
                u16::from(5 - done) * 4,
            );
            let button = Button::new("Next update")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || next.update(|step| *step = (*step + 1) % 6));
            let all = Column::new([Widget::from(status), button.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0);
            SizedBox::new().width(400.0).child(all).into()
        },
    )
}
```

## ui/kokonutui/order_status.rs

```rust
//! A delivery on its way: a courier moves along a map to the door.

use super::super::{
    card::Card,
    drawing::{dashes, filling, middles, square, stroke},
    motion::glide,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, rendering::FillRule};
use std::{sync::Arc, time::Duration};

#[derive(Clone, Debug)]
pub struct OrderStatus {
    shop: String,
    goal: String,
    /// The part of the way that is done, from 0 to 1.
    progress: f32,
    minutes: u16,
}

/// The streets that it takes, as parts of the map.
const WAY: [(f32, f32); 6] = [
    (0.1, 0.75),
    (0.3, 0.75),
    (0.3, 0.3),
    (0.62, 0.3),
    (0.62, 0.62),
    (0.9, 0.62),
];

impl OrderStatus {
    /// `goal` is where it goes. Give it a new `progress` and `minutes` as
    /// news comes in: the courier moves there.
    #[must_use]
    pub fn new(
        shop: impl Into<String>,
        goal: impl Into<String>,
        progress: f32,
        minutes: u16,
    ) -> Self {
        Self {
            shop: shop.into(),
            goal: goal.into(),
            progress: progress.clamp(0.0, 1.0),
            minutes,
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        const STEPS: [&str; 3] = ["Being made", "On its way", "Delivered"];
        let step = if self.progress <= 0.0 {
            0
        } else if self.progress < 1.0 {
            1
        } else {
            2
        };
        let when = match (step, self.minutes) {
            (2, _) => "It is there".to_owned(),
            (_, 1) => "1 minute".to_owned(),
            (_, minutes) => format!("{minutes} minutes"),
        };
        let look = Map {
            land: theme.muted,
            street: theme.background,
            way: theme.muted_foreground,
            done: 0.0,
        };
        let map = glide(
            self.progress,
            self.progress,
            Duration::from_millis(900),
            move |done| filling(Map { done, ..look }, draw),
        );
        let map = SizedBox::new()
            .height(170.0)
            .child(ClipRRect::new(BorderRadius::circular(theme.radius), map));
        let map = Semantics::new(map)
            .role(SemanticRole::ProgressBar)
            .label(format!("From {} to {}", self.shop, self.goal))
            .value(format!("{:.0}%", self.progress * 100.0));
        let words = Column::new([
            Text::new(when).style(Theme::title(theme.card_foreground)),
            Text::new(format!("{} · {}", STEPS[step], self.goal))
                .style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let words = Semantics::new(words).live_region(true);
        let bars = STEPS.iter().enumerate().map(|(index, name)| {
            let reached = index <= step;
            let (color, words) = if reached {
                (hex(0x0022_c55e), theme.card_foreground)
            } else {
                (theme.input, theme.muted_foreground)
            };
            let bar = Container::new().height(4.0).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(2.0)),
            );
            let name = Text::new(*name).style(Theme::small(words));
            Expanded::new(
                Column::new([Widget::from(bar), name.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(6.0),
            )
        });
        let content = Column::new([
            Widget::from(words),
            map.into(),
            Row::new(bars).spacing(8.0).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(14.0);
        Card::new().child(content).into()
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Map {
    land: Color,
    street: Color,
    way: Color,
    done: f32,
}

fn draw(map: &Map, canvas: &mut Canvas, size: Size) {
    let place = |(x, y): (f32, f32)| Offset::new(x * size.width, y * size.height);
    let fill = |color: Color| Paint::new().color(color);
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.draw_rect(all, &fill(map.land));
    // One block between the streets.
    let park = Rect::from_origin_size(
        place((0.367, 0.3)),
        Size::new(size.width * 0.16, size.height * 0.32),
    );
    canvas.draw_rect(park, &fill(mix(map.land, hex(0x0022_c55e), 30)));
    let street = stroke(map.street, 9.0);
    let cell = size.width * 0.16;
    for x in middles(size.width, cell) {
        let x = cell.mul_add(-0.2, x);
        canvas.draw_line(Offset::new(x, 0.0), Offset::new(x, size.height), &street);
    }
    for y in [0.3, 0.62, 0.75] {
        canvas.draw_line(place((0.0, y)), place((1.0, y)), &street);
    }
    let points = WAY.map(place);
    let mut path = Path::builder();
    path.add_polygon(&points, false);
    canvas.draw_path(
        Arc::new(path.build()),
        &stroke(map.street, 9.0),
        FillRule::NonZero,
    );
    let ahead = stroke(map.way, 3.0);
    for [from, to] in dashes(&points, 5.0, 8.0) {
        canvas.draw_line(from, to, &ahead);
    }
    let mut path = Path::builder();
    path.add_polygon(&points, false);
    let Some(way) = path.build().compute_metrics(false).next() else {
        return;
    };
    let blue = hex(0x003b_82f6);
    let here = map.done * way.length();
    if here > 0.0 {
        let done = Arc::new(way.extract_path(0.0, here, true));
        canvas.draw_path(done, &stroke(blue, 5.0), FillRule::NonZero);
    }
    canvas.draw_oval(square(points[0], 7.0), &fill(map.way));
    canvas.draw_oval(square(points[0], 3.0), &fill(Color::WHITE));
    let door = points[WAY.len() - 1];
    canvas.draw_oval(square(door, 9.0), &fill(hex(0x0022_c55e)));
    canvas.draw_oval(square(door, 3.5), &fill(Color::WHITE));
    if let Some(at) = way.tangent_for_offset(here) {
        canvas.draw_oval(square(at.position, 12.0), &fill(Color::WHITE));
        canvas.draw_oval(square(at.position, 9.0), &fill(blue));
    }
}

impl From<OrderStatus> for Widget {
    fn from(value: OrderStatus) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
