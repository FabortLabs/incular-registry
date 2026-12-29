# Boarding pass

A boarding pass, with the changes since it was issued picked out.

```sh
cargo incular add kokonutui/boarding_pass
```

- Works with incular 0.1.6
- Also adds: drawing, marks, theme

## Usage

```rust
use crate::ui::kokonutui::boarding_pass::{BoardingPass, FlightStatus, Stop};
use incular::prelude::*;

pub fn preview() -> Widget {
    let pass = BoardingPass::new(
        "Northwind NW 482",
        Stop::new("LIS", "Lisbon", "14:35"),
        Stop::new("VIE", "Vienna", "19:10"),
        "Mara Lindqvist",
    )
    .status(FlightStatus::Delayed)
    .changed("Gate", "B12", "C4")
    .detail("Boards", "14:05")
    .detail("Seat", "18A")
    .note("Friday 12 June. Doors close 15 minutes before departure.");
    SizedBox::new().width(400.0).child(pass).into()
}
```

## Examples

### On time

```rust
use crate::ui::kokonutui::boarding_pass::{BoardingPass, FlightStatus, Stop};
use incular::prelude::*;

pub fn on_time() -> Widget {
    let pass = BoardingPass::new(
        "Northwind NW 311",
        Stop::new("VIE", "Vienna", "08:20"),
        Stop::new("OSL", "Oslo", "10:45"),
        "Mara Lindqvist",
    )
    .status(FlightStatus::OnTime)
    .detail("Gate", "F07")
    .detail("Seat", "4C");
    SizedBox::new().width(400.0).child(pass).into()
}
```

## ui/kokonutui/boarding_pass.rs

```rust
//! A boarding pass, with the changes since it was issued picked out.

use super::super::{
    drawing::{behind, filling, scatter, square, stroke},
    marks::{Mark, mark},
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{
    f32::consts::{FRAC_PI_2, PI},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FlightStatus {
    #[default]
    OnTime,
    Boarding,
    Delayed,
    Cancelled,
}

impl FlightStatus {
    const fn look(self) -> (&'static str, Color) {
        match self {
            Self::OnTime => ("On time", hex(0x0016_a34a)),
            Self::Boarding => ("Boarding", hex(0x0025_63eb)),
            Self::Delayed => ("Delayed", hex(0x00ea_580c)),
            Self::Cancelled => ("Cancelled", hex(0x00dc_2626)),
        }
    }
}

/// One end of the flight.
#[derive(Clone, Debug)]
pub struct Stop {
    pub code: String,
    pub city: String,
    pub time: String,
}

impl Stop {
    #[must_use]
    pub fn new(code: impl Into<String>, city: impl Into<String>, time: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            city: city.into(),
            time: time.into(),
        }
    }
}

/// Needs a width of about 320 pixels or more.
#[derive(Clone, Debug)]
pub struct BoardingPass {
    flight: String,
    from: Stop,
    to: Stop,
    passenger: String,
    status: FlightStatus,
    details: Vec<Detail>,
    note: Option<String>,
}

/// Something like the gate, with what it was before.
#[derive(Clone, Debug)]
struct Detail {
    label: String,
    value: String,
    before: Option<String>,
}

/// How far down from the tear line the stub reaches.
const STUB: f32 = 72.0;

impl BoardingPass {
    /// `flight` is the airline and number.
    #[must_use]
    pub fn new(
        flight: impl Into<String>,
        from: Stop,
        to: Stop,
        passenger: impl Into<String>,
    ) -> Self {
        Self {
            flight: flight.into(),
            from,
            to,
            passenger: passenger.into(),
            status: FlightStatus::default(),
            details: Vec::new(),
            note: None,
        }
    }

    #[must_use]
    pub fn status(mut self, status: FlightStatus) -> Self {
        self.status = status;
        self
    }

    /// Adds something like the gate, the seat or the time of boarding.
    #[must_use]
    pub fn detail(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.push(Detail {
            label: label.into(),
            value: value.into(),
            before: None,
        });
        self
    }

    /// Like [`detail`](Self::detail), for something that has changed.
    #[must_use]
    pub fn changed(
        mut self,
        label: impl Into<String>,
        before: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.details.push(Detail {
            label: label.into(),
            value: value.into(),
            before: Some(before.into()),
        });
        self
    }

    /// A line below, such as the date.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (status, color) = self.status.look();
        let quiet = theme.muted_foreground;
        let badge = Container::new()
            .padding(EdgeInsets::symmetric(10.0, 4.0))
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.card, color, 12))
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(Text::new(status).style(Theme::small(mix(color, theme.card_foreground, 45))));
        let header = Row::new([
            Widget::from(Expanded::new(
                Text::new(self.flight.clone()).style(Theme::label(theme.card_foreground)),
            )),
            badge.into(),
        ])
        .spacing(8.0);
        let route = Row::new([
            Widget::from(Expanded::new(stop(
                theme,
                &self.from,
                CrossAxisAlignment::Start,
            ))),
            mark(Mark::ArrowRight, 20.0, quiet),
            Expanded::new(stop(theme, &self.to, CrossAxisAlignment::End)).into(),
        ])
        .spacing(12.0);
        let mut parts: Vec<Widget> = vec![header.into(), route.into()];
        if !self.details.is_empty() {
            let details = self.details.iter();
            let details = details.map(|detail| Expanded::new(detail.build(theme)));
            parts.push(
                Row::new(details)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(8.0)
                    .into(),
            );
        }
        if let Some(note) = &self.note {
            parts.push(Text::new(note.clone()).style(Theme::small(quiet)).into());
        }
        let top = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0);
        let pass = Column::new([
            Widget::from(Padding::new(EdgeInsets::all(20.0), top)),
            SizedBox::new()
                .height(STUB)
                .child(Padding::new(
                    EdgeInsets::symmetric(20.0, 14.0),
                    self.stub(theme),
                ))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let paper = (theme.card, theme.border, theme.radius + 6.0);
        behind(pass, paper, draw_paper)
    }

    fn stub(&self, theme: &Theme) -> Widget {
        let seed = self.passenger.chars().chain(self.flight.chars());
        let seed = seed.fold(7_u16, |seed, letter| {
            let code = u16::try_from(u32::from(letter) % 251).unwrap_or(0);
            seed.wrapping_mul(31).wrapping_add(code)
        });
        let name = Column::new([
            Text::new("Passenger").style(Theme::small(theme.muted_foreground)),
            Text::new(self.passenger.clone())
                .style(Theme::label(theme.card_foreground))
                .max_lines(Some(1)),
        ])
        .main_axis_alignment(MainAxisAlignment::Center)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let code = filling(
            (seed, theme.card_foreground),
            |(seed, color), canvas, size| {
                draw_bars(*seed, *color, canvas, size);
            },
        );
        Row::new([
            Widget::from(Expanded::new(name)),
            SizedBox::new().width(120.0).height(44.0).child(code).into(),
        ])
        .spacing(16.0)
        .into()
    }
}

fn stop(theme: &Theme, stop: &Stop, side: CrossAxisAlignment) -> Widget {
    let code = TextStyle::new()
        .font_size(30.0)
        .line_height_absolute(36.0)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(theme.card_foreground);
    Column::new([
        Text::new(stop.code.clone()).style(code),
        Text::new(format!("{} · {}", stop.city, stop.time))
            .style(Theme::small(theme.muted_foreground)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(side)
    .into()
}

impl Detail {
    fn build(&self, theme: &Theme) -> Widget {
        let quiet = Theme::small(theme.muted_foreground);
        let changed = mix(hex(0x00ea_580c), theme.card_foreground, 40);
        let value = |color| Text::new(self.value.clone()).style(Theme::title(color));
        let shown: Widget = self.before.as_ref().map_or_else(
            || value(theme.card_foreground).into(),
            |before| {
                let row = Row::new([
                    Widget::from(value(changed)),
                    Text::new(before.clone())
                        .style(quiet.clone().decoration(TextDecoration::LINE_THROUGH))
                        .into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0);
                Semantics::new(ExcludeSemantics::new(row))
                    .role(SemanticRole::Text)
                    .label(format!("{}, was {before}", self.value))
                    .into()
            },
        );
        Column::new([
            Widget::from(Text::new(self.label.clone()).style(quiet)),
            shown,
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .into()
    }
}

/// The card with a notch at each end of the dashed tear line.
fn draw_paper((fill, border, radius): &(Color, Color, f32), canvas: &mut Canvas, size: Size) {
    /// The radius of the notches.
    const NOTCH: f32 = 8.0;
    let tear = size.height - STUB;
    let (width, height) = (size.width - 0.5, size.height - 0.5);
    let (left, right) = (Offset::new(0.5, tear), Offset::new(width, tear));
    let mut path = Path::builder();
    path.move_to(Offset::new(*radius, 0.5))
        .line_to(Offset::new(width - radius, 0.5))
        .quadratic_to(Offset::new(width, 0.5), Offset::new(width, *radius))
        .arc_to(square(right, NOTCH), -FRAC_PI_2, -PI, false)
        .line_to(Offset::new(width, height - radius))
        .quadratic_to(
            Offset::new(width, height),
            Offset::new(width - radius, height),
        )
        .line_to(Offset::new(*radius, height))
        .quadratic_to(Offset::new(0.5, height), Offset::new(0.5, height - radius))
        .arc_to(square(left, NOTCH), FRAC_PI_2, -PI, false)
        .line_to(Offset::new(0.5, *radius))
        .quadratic_to(Offset::new(0.5, 0.5), Offset::new(*radius, 0.5));
    path.close();
    let path = Arc::new(path.build());
    let paint = Paint::new().color(*fill);
    canvas.draw_path(path.clone(), &paint, FillRule::NonZero);
    canvas.draw_path(path, &stroke(*border, 1.0), FillRule::NonZero);
    let ends = (NOTCH + 6.0, size.width - NOTCH - 6.0);
    let dashes = (0..u16::MAX).map(|index| f32::from(index).mul_add(10.0, ends.0));
    for x in dashes.take_while(|x| *x < ends.1) {
        let dash = Rect::from_origin_size(Offset::new(x, tear - 0.5), Size::new(5.0, 1.0));
        canvas.draw_rect(dash, &Paint::new().color(*border));
    }
}

/// Bars that look like a code but do not stand for anything.
fn draw_bars(seed: u16, color: Color, canvas: &mut Canvas, size: Size) {
    /// The bars and gaps.
    const BARS: u16 = 48;
    let widths = (0..BARS).map(|index| scatter(seed.wrapping_add(index)).mul_add(2.0, 1.0));
    let widths: Vec<f32> = widths.collect();
    let unit = size.width / widths.iter().sum::<f32>();
    let mut x = 0.0;
    for (index, width) in widths.iter().enumerate() {
        if index % 2 == 0 {
            let bar =
                Rect::from_origin_size(Offset::new(x, 0.0), Size::new(width * unit, size.height));
            canvas.draw_rect(bar, &Paint::new().color(color));
        }
        x += width * unit;
    }
}

impl From<BoardingPass> for Widget {
    fn from(value: BoardingPass) -> Self {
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
