# Stat

One figure with its name, its trend and a note.

```sh
cargo incular add diceui/stat
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::diceui::stat::{Stat, Trend};
use incular::prelude::*;

pub fn preview() -> Widget {
    Stat::new("Revenue", "$45,231")
        .trend(Trend::Good, "↑ 12% since March")
        .into()
}
```

## Examples

### Bad news

More is not always better: you say which it is.

```rust
use crate::ui::diceui::stat::{Stat, Trend};
use incular::prelude::*;

pub fn bad() -> Widget {
    Stat::new("Failed payments", "23")
        .trend(Trend::Bad, "↑ 4 since March")
        .description("Out of 1,204")
        .into()
}
```

### Indicator

```rust
use crate::ui::{
    badge::{Badge, BadgeVariant},
    diceui::stat::Stat,
};
use incular::prelude::*;

pub fn indicator() -> Widget {
    let live = Badge::new("Live").variant(BadgeVariant::Outline);
    Stat::new("People here now", "318").indicator(live).into()
}
```

## ui/diceui/stat.rs

```rust
//! One figure with its name, its trend and a note.

use super::super::theme::{Theme, hex, mix};
use incular::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Trend {
    /// Better than before.
    Good,
    /// Worse than before.
    Bad,
    Neutral,
}

#[derive(Clone)]
pub struct Stat {
    label: String,
    value: String,
    trend: Option<(Trend, String)>,
    description: Option<String>,
    indicator: Option<Widget>,
}

impl Stat {
    /// `value` is shown as given, such as `$45,231`.
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            trend: None,
            description: None,
            indicator: None,
        }
    }

    /// The change, such as `↑ 12% since March`. The colour only underlines
    /// what the text says.
    #[must_use]
    pub fn trend(mut self, trend: Trend, text: impl Into<String>) -> Self {
        self.trend = Some((trend, text.into()));
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon or a badge in the corner.
    #[must_use]
    pub fn indicator(mut self, indicator: impl Into<Widget>) -> Self {
        self.indicator = Some(indicator.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let line = |text: &str, style: TextStyle| -> Widget { Text::new(text).style(style).into() };
        let mut lines = vec![
            line(&self.label, Theme::label(theme.muted_foreground)),
            line(
                &self.value,
                Theme::title(theme.card_foreground)
                    .font_size(24.0)
                    .line_height_absolute(32.0),
            ),
        ];
        if let Some((trend, text)) = &self.trend {
            let color = match trend {
                Trend::Good => mix(hex(0x05_96_69), theme.card_foreground, 30),
                Trend::Bad => mix(hex(0xdc_26_26), theme.card_foreground, 30),
                Trend::Neutral => theme.muted_foreground,
            };
            lines.push(line(
                text,
                Theme::small(color).font_weight(FontWeight::MEDIUM),
            ));
        }
        lines.extend(
            self.description
                .as_ref()
                .map(|text| line(text, Theme::small(theme.muted_foreground))),
        );
        let text = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0);
        let mut parts: Vec<Widget> = vec![Expanded::new(text).into()];
        parts.extend(self.indicator.clone());
        let card = Container::new()
            .padding(EdgeInsets::all(16.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(
                Row::new(parts)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(16.0),
            );
        Semantics::new(card)
            .container(true)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .into()
    }
}

impl From<Stat> for Widget {
    fn from(value: Stat) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
