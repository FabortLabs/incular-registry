# Context meter

How full an assistant's context window is, and with what.

```sh
cargo incular add kokonutui/context_meter
```

- Works with incular 0.1.6
- Also adds: button, drawing, figures, letters, theme

## Usage

```rust
use crate::ui::kokonutui::context_meter::{ContextMeter, ContextSegment};
use incular::prelude::*;

pub fn preview() -> Widget {
    let segments = [
        ContextSegment::new("System prompt", 3_100),
        ContextSegment::new("Tools", 14_200),
        ContextSegment::new("Files", 38_600),
        ContextSegment::new("Messages", 61_000),
    ];
    let meter = ContextMeter::new(200_000, segments)
        .compact_at(0.8)
        .on_compact(|| {});
    SizedBox::new().width(360.0).child(meter).into()
}
```

## ui/kokonutui/context_meter.rs

```rust
//! How full an assistant's context window is, and with what.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::filling,
    figures::grouped,
    letters::run,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// Part of the context window.
#[derive(Clone, Debug)]
pub struct ContextSegment {
    label: String,
    tokens: u32,
    color: Option<Color>,
}

impl ContextSegment {
    #[must_use]
    pub fn new(label: impl Into<String>, tokens: u32) -> Self {
        Self {
            label: label.into(),
            tokens,
            color: None,
        }
    }

    /// The default goes by its place in the list.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// As wide as its parent, which must be bounded.
#[derive(Clone)]
pub struct ContextMeter {
    segments: Vec<ContextSegment>,
    limit: u32,
    compact_at: Option<f32>,
    on_compact: Option<Rc<dyn Fn()>>,
}

/// The colours of the segments, in turn.
const COLORS: [Color; 5] = [
    hex(0x0094_a3b8),
    hex(0x00a7_8bfa),
    hex(0x00fb_923c),
    hex(0x000e_a5e9),
    hex(0x0014_b8a6),
];

impl ContextMeter {
    /// `limit` is the size of the whole window, in tokens.
    #[must_use]
    pub fn new(limit: u32, segments: impl IntoIterator<Item = ContextSegment>) -> Self {
        Self {
            segments: segments.into_iter().collect(),
            limit: limit.max(1),
            compact_at: None,
            on_compact: None,
        }
    }

    /// Marks the part of the window, from 0 to 1, at which the conversation is
    /// made shorter.
    #[must_use]
    pub fn compact_at(mut self, part: f32) -> Self {
        self.compact_at = Some(part.clamp(0.0, 1.0));
        self
    }

    /// Adds a button that makes the conversation shorter now.
    #[must_use]
    pub fn on_compact(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_compact = Some(Rc::new(callback));
        self
    }

    /// The tokens in use.
    #[must_use]
    pub fn used(&self) -> u32 {
        let tokens = self.segments.iter().map(|segment| segment.tokens);
        tokens.fold(0, u32::saturating_add)
    }

    fn part(&self, tokens: u32) -> f32 {
        Duration::from_secs(tokens.into()).div_duration_f32(Duration::from_secs(self.limit.into()))
    }

    fn build(&self, theme: &Theme) -> Widget {
        let used = self.used();
        let percent = grouped(f64::from(used) * 100.0 / f64::from(self.limit), 0);
        let total = format!("{} of {} tokens", tokens(used), tokens(self.limit));
        let quiet = Theme::small(theme.muted_foreground);
        let mut header: Vec<Widget> = vec![
            Text::new(format!("{percent}%"))
                .style(Theme::title(theme.foreground))
                .into(),
            Expanded::new(Text::new(total.clone()).style(quiet.clone())).into(),
        ];
        if let Some(on_compact) = self.on_compact.clone() {
            let compact = Button::new("Compact")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || on_compact());
            header.push(compact.into());
        }
        let colors = self.segments.iter().zip(COLORS.iter().cycle());
        let colors: Vec<Color> = colors
            .map(|(segment, color)| segment.color.unwrap_or(*color))
            .collect();
        let bar = Semantics::new(ExcludeSemantics::new(self.bar(theme, &colors)))
            .role(SemanticRole::Meter)
            .label("Context")
            .value(format!("{percent}%, {total}"));
        let legend = self.segments.iter().zip(colors).map(|(segment, color)| {
            let swatch = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(2.0)),
            );
            let label = Text::new(segment.label.clone()).style(Theme::small(theme.foreground));
            let count = Text::new(tokens(segment.tokens)).style(quiet.clone());
            let row = Row::new([
                Widget::from(swatch),
                Expanded::new(label).into(),
                count.into(),
            ]);
            Widget::from(row.spacing(8.0))
        });
        let legend = Column::new(legend)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        Column::new([
            Widget::from(Row::new(header).spacing(8.0)),
            bar.into(),
            legend.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0)
        .into()
    }

    fn bar(&self, theme: &Theme, colors: &[Color]) -> Widget {
        let parts: Rc<[(f32, Color)]> = self
            .segments
            .iter()
            .zip(colors)
            .map(|(segment, color)| (self.part(segment.tokens), *color))
            .collect();
        let (limit, empty) = (self.compact_at, theme.muted);
        let line = mix(theme.background, theme.foreground, 60);
        let grown = run(1.0, Duration::from_millis(600), move |phase| {
            let bar = Bar {
                parts: parts.clone(),
                shown: Curve::EaseOut.transform(phase.clamp(0.0, 1.0)),
                limit,
                empty,
                line,
            };
            filling(bar, draw)
        });
        let bar = ClipRRect::new(BorderRadius::circular(4.0), grown);
        SizedBox::new().height(12.0).child(bar).into()
    }
}

/// Such as "950", "14.2k" or "1.5M".
#[must_use]
pub fn tokens(count: u32) -> String {
    let short = |unit: f64, name: &str| {
        let text = grouped(f64::from(count) / unit, 1);
        format!("{}{name}", text.strip_suffix(".0").unwrap_or(&text))
    };
    match count {
        0..1_000 => count.to_string(),
        1_000..999_950 => short(1e3, "k"),
        _ => short(1e6, "M"),
    }
}

#[derive(PartialEq)]
struct Bar {
    parts: Rc<[(f32, Color)]>,
    shown: f32,
    limit: Option<f32>,
    empty: Color,
    line: Color,
}

fn draw(bar: &Bar, canvas: &mut Canvas, size: Size) {
    let mut block = |from: f32, width: f32, color: Color| {
        let area = Rect::from_origin_size(Offset::new(from, 0.0), Size::new(width, size.height));
        canvas.draw_rect(area, &Paint::new().color(color));
    };
    block(0.0, size.width, bar.empty);
    let mut start = 0.0;
    for (part, color) in bar.parts.iter() {
        let width = (part * bar.shown * size.width).min(size.width - start);
        // A gap between neighbours tells them apart without the colour.
        block(start, (width - 1.5).max(0.0), *color);
        start += width;
    }
    if let Some(limit) = bar.limit {
        block(limit.mul_add(size.width, -1.0), 2.0, bar.line);
    }
}

impl From<ContextMeter> for Widget {
    fn from(value: ContextMeter) -> Self {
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
