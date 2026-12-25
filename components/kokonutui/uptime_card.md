# Uptime card

How services have done lately, one bar for each day.

```sh
cargo incular add kokonutui/uptime_card
```

- Works with incular 0.1.6
- Also adds: card, drawing, figures, theme, tooltip

## Usage

```rust
use crate::ui::kokonutui::uptime_card::{Day, UptimeCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = |odd: Vec<(u8, Day)>| {
        (0..45_u8).map(move |index| {
            let found = odd.iter().find(|(day, _)| *day == index);
            found.map_or(Day::Up, |(_, day)| day.clone())
        })
    };
    let card = UptimeCard::new("Status")
        .service(
            "Website",
            days(vec![(20, Day::Down(42, "A disk was full.".into()))]),
        )
        .service(
            "Uploads",
            days(vec![
                (0, Day::Unknown),
                (1, Day::Unknown),
                (31, Day::Degraded(90, "The queue was long.".into())),
            ]),
        );
    SizedBox::new().width(420.0).child(card).into()
}
```

## ui/kokonutui/uptime_card.rs

```rust
//! How services have done lately, one bar for each day.

use super::super::{
    card::Card,
    drawing::filling,
    figures::grouped,
    theme::{Theme, hex},
    tooltip::Tooltip,
};
use incular::prelude::*;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Day {
    #[default]
    Up,
    /// Slow or partly broken, for this many minutes, with what happened.
    Degraded(u16, String),
    /// Not there, for this many minutes, with what happened.
    Down(u16, String),
    /// Nothing is known.
    Unknown,
}

impl Day {
    fn color(&self, theme: &Theme) -> Color {
        match self {
            Self::Up => hex(0x0022_c55e),
            Self::Degraded(..) => hex(0x00f5_9e0b),
            Self::Down(..) => hex(0x00ef_4444),
            Self::Unknown => theme.input,
        }
    }

    /// The minutes that were lost. A slow minute counts half.
    fn lost(&self) -> f64 {
        match self {
            Self::Degraded(minutes, _) => f64::from(*minutes) / 2.0,
            Self::Down(minutes, _) => f64::from(*minutes),
            Self::Up | Self::Unknown => 0.0,
        }
    }
}

/// The percentage of time a service was there over `days`, if any is known.
#[must_use]
pub fn uptime(days: &[Day]) -> Option<f64> {
    /// The minutes in a day.
    const DAY: f64 = 1440.0;
    let known = days.iter().filter(|day| **day != Day::Unknown);
    let minutes = known.clone().map(|_| DAY).sum::<f64>();
    let lost = known.map(Day::lost).sum::<f64>();
    (minutes > 0.0).then_some((1.0 - lost / minutes) * 100.0)
}

#[derive(Clone, Debug)]
pub struct UptimeCard {
    title: String,
    services: Vec<(String, Vec<Day>)>,
}

impl UptimeCard {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            services: Vec::new(),
        }
    }

    /// Adds a service with its days, the oldest first.
    #[must_use]
    pub fn service(mut self, name: impl Into<String>, days: impl IntoIterator<Item = Day>) -> Self {
        self.services
            .push((name.into(), days.into_iter().collect()));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let last = self.services.iter().filter_map(|(_, days)| days.last());
        let trouble = last
            .filter(|day| matches!(day, Day::Down(..) | Day::Degraded(..)))
            .count();
        let (summary, color) = match trouble {
            0 => ("All systems normal".into(), Day::Up.color(theme)),
            1 => ("1 service has trouble".into(), hex(0x00f5_9e0b)),
            _ => (format!("{trouble} services have trouble"), hex(0x00f5_9e0b)),
        };
        let dot = Container::new().width(8.0).height(8.0).decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(4.0)),
        );
        let header = Row::new([
            Widget::from(Expanded::new(
                Text::new(self.title.clone()).style(Theme::title(theme.card_foreground)),
            )),
            dot.into(),
            Text::new(summary)
                .style(Theme::small(theme.muted_foreground))
                .into(),
        ])
        .spacing(8.0);
        let mut parts = vec![Widget::from(header)];
        let services = self.services.iter();
        parts.extend(services.map(|(name, days)| service(theme, name, days)));
        let content = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(18.0);
        Card::new().child(content).into()
    }
}

fn service(theme: &Theme, name: &str, days: &[Day]) -> Widget {
    let share = uptime(days).map_or_else(
        || "No data".into(),
        |share| format!("{}% up", grouped(share, 2)),
    );
    let quiet = Theme::small(theme.muted_foreground);
    let header = Row::new([
        Widget::from(Expanded::new(
            Text::new(name).style(Theme::label(theme.card_foreground)),
        )),
        Text::new(share).style(quiet).into(),
    ])
    .spacing(8.0);
    let bars = days.iter().enumerate().map(|(index, day)| {
        let ago = days.len() - 1 - index;
        let bar =
            SizedBox::new()
                .height(28.0)
                .child(filling(day.color(theme), |color, canvas, size| {
                    draw(*color, canvas, size);
                }));
        Expanded::new(match day {
            Day::Down(minutes, what) | Day::Degraded(minutes, what) => {
                let when = match ago {
                    0 => "Today".into(),
                    1 => "Yesterday".into(),
                    _ => format!("{ago} days ago"),
                };
                let state = if matches!(day, Day::Down(..)) {
                    "down"
                } else {
                    "slow"
                };
                let text = format!("{when}: {state} for {minutes} min. {what}");
                let named = Semantics::new(bar)
                    .role(SemanticRole::Image)
                    .label(text.clone());
                Tooltip::new(text, named).into()
            }
            Day::Up | Day::Unknown => Widget::from(bar),
        })
    });
    Column::new([Widget::from(header), Row::new(bars).into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0)
        .into()
}

fn draw(color: Color, canvas: &mut Canvas, size: Size) {
    let area = Rect::from_origin_size(
        Offset::new(1.0, 0.0),
        Size::new((size.width - 2.0).max(1.0), size.height),
    );
    let bar = RRect::uniform(area, (size.width / 4.0).min(3.0));
    canvas.draw_rrect(bar, &Paint::new().color(color));
}

impl From<UptimeCard> for Widget {
    fn from(value: UptimeCard) -> Self {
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
