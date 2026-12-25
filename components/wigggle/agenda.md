# Agenda

What is planned for a day.

```sh
cargo incular add wigggle/agenda
```

- Works with incular 0.1.6
- Also adds: theme, wigggle/hues, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::agenda::Agenda;
use incular::prelude::*;

pub fn preview() -> Widget {
    Agenda::new("Thursday", 14)
        .plan("Stand-up", "9:00 – 9:15")
        .plan("Lunch with Ines", "12:30")
        .plan("Dentist", "16:45 – 17:15")
        .into()
}
```

## Examples

### A free day

```rust
use crate::ui::wigggle::agenda::Agenda;
use incular::prelude::*;

pub fn free() -> Widget {
    Agenda::new("Sunday", 17).into()
}
```

## ui/wigggle/agenda.rs

```rust
//! What is planned for a day.

use super::{
    super::theme::Theme,
    hues::hue,
    tile::{Shape, digits, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// There is room for three things.
#[derive(Clone, Debug)]
pub struct Agenda {
    weekday: String,
    day: u8,
    plans: Vec<(String, String)>,
}

impl Agenda {
    /// `weekday` is written out, and `day` is that of the month.
    #[must_use]
    pub fn new(weekday: impl Into<String>, day: u8) -> Self {
        Self {
            weekday: weekday.into(),
            day,
            plans: Vec::new(),
        }
    }

    /// `time` is shown as given, such as `9:00 – 9:30`.
    #[must_use]
    pub fn plan(mut self, name: impl Into<String>, time: impl Into<String>) -> Self {
        if self.plans.len() < 3 {
            self.plans.push((name.into(), time.into()));
        }
        self
    }

    fn row(index: usize, plan: &(String, String), theme: &Theme) -> Widget {
        let mark = Container::new().width(4.0).height(32.0).decoration(
            BoxDecoration::new()
                .color(hue(index))
                .border_radius(BorderRadius::circular(2.0)),
        );
        let one = |text: &String, style: TextStyle| {
            Text::new(text.clone())
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let texts = Column::new([
            one(&plan.0, Theme::label(theme.card_foreground)),
            one(&plan.1, Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        Row::new([Widget::from(mark), Expanded::new(texts).into()])
            .spacing(10.0)
            .into()
    }
}

impl From<Agenda> for Widget {
    fn from(value: Agenda) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let date = Column::new([
                Text::new(value.weekday.clone())
                    .style(Theme::small(theme.destructive_text()))
                    .max_lines(Some(1)),
                Text::new(value.day.to_string()).style(digits(theme.card_foreground, 44.0)),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Start);
            let plans: Vec<Self> = if value.plans.is_empty() {
                let free = Text::new("Nothing planned");
                vec![free.style(Theme::text(theme.muted_foreground)).into()]
            } else {
                let plans = value.plans.iter().enumerate();
                plans
                    .map(|(index, plan)| Agenda::row(index, plan, &theme))
                    .collect()
            };
            let plans = Column::new(plans)
                .main_axis_alignment(MainAxisAlignment::Center)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0);
            let content = Row::new([
                Self::from(SizedBox::new().width(104.0).child(date)),
                Expanded::new(plans).into(),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
            let said = value.plans.iter();
            let said = said.map(|(name, time)| format!("{name}, {time}"));
            let said: Vec<String> = said.collect();
            Semantics::new(ExcludeSemantics::new(tile(&theme, Shape::Wide, content)))
                .role(SemanticRole::Image)
                .label(format!("{} {}", value.weekday, value.day))
                .value(if said.is_empty() {
                    "Nothing planned".to_owned()
                } else {
                    said.join("; ")
                })
                .into()
        })
        .into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
