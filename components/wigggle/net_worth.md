# Net worth

A value over the months, which the pointer can look up.

```sh
cargo incular add wigggle/net_worth
```

- Works with incular 0.1.6
- Also adds: letters, pressable, theme, wigggle/hues, wigggle/spark, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::net_worth::NetWorth;
use incular::prelude::*;

pub fn preview() -> Widget {
    NetWorth::new(
        "Savings",
        [
            ("January", 8_200.0),
            ("February", 8_650.0),
            ("March", 8_400.0),
            ("April", 9_100.0),
            ("May", 9_900.0),
            ("June", 9_600.0),
            ("July", 10_400.0),
            ("August", 11_250.0),
        ],
        |value| format!("€{value:.0}"),
    )
    .into()
}
```

## ui/wigggle/net_worth.rs

```rust
//! A value over the months, which the pointer can look up.

use super::{
    super::{letters::position, pressable::Pressable, theme::Theme},
    hues::{percent, trend},
    spark::spark,
    tile::{Shape, digits, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

type Write = Rc<dyn Fn(f32) -> String>;

/// Each point has a name, such as its month. Point at the line, or use the
/// arrow keys, to see an earlier one.
#[derive(Clone)]
pub struct NetWorth {
    title: String,
    points: Rc<[(String, f32)]>,
    write: Write,
}

impl NetWorth {
    /// `write` makes the text of a value, such as `€12,400`.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        points: impl IntoIterator<Item = (impl Into<String>, f32)>,
        write: impl Fn(f32) -> String + 'static,
    ) -> Self {
        let points = points.into_iter();
        Self {
            title: title.into(),
            points: points.map(|(name, value)| (name.into(), value)).collect(),
            write: Rc::new(write),
        }
    }

    fn head(&self, shown: usize, theme: &Theme) -> Widget {
        let Some((name, value)) = self.points.get(shown) else {
            return SizedBox::shrink().into();
        };
        let first = self.points.first().map_or(*value, |(_, first)| *first);
        let change = f64::from((value - first) / first.max(f32::MIN_POSITIVE)) * 100.0;
        let note = Row::new([
            Text::new(percent(change)).style(Theme::small(trend(theme, change))),
            Text::new(name.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .spacing(8.0);
        Column::new([
            Widget::from(Text::new(self.title.clone()).style(Theme::small(theme.muted_foreground))),
            Text::new((self.write)(*value))
                .style(digits(theme.card_foreground, 28.0))
                .into(),
            note.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .into()
    }

    fn build(&self, pointed: &Signal<Option<usize>>, theme: &Theme) -> Widget {
        let last = self.points.len().saturating_sub(1);
        let shown = pointed.get().unwrap_or(last).min(last);
        let values: Vec<f32> = self.points.iter().map(|(_, value)| *value).collect();
        let line = spark(&values, theme.primary, Some(shown));
        let (count, signal) = (values.len(), pointed.clone());
        let chart = LayoutBuilder::new(move |_, room| {
            let wide = room.max_width();
            let near = move |x: f32| {
                let near = |one: &usize, other: &usize| {
                    let far = |index: usize| {
                        let along = position(index) / (position(count) - 1.0).max(1.0);
                        along.mul_add(wide, -x).abs()
                    };
                    far(*one).total_cmp(&far(*other))
                };
                (0..count).min_by(near)
            };
            let (enter, moved, exit) = (signal.clone(), signal.clone(), signal.clone());
            MouseRegion::new(line.clone())
                .on_enter(move |event| {
                    enter.set(near(event.local_position.x));
                })
                .on_hover(move |event| {
                    moved.set(near(event.local_position.x));
                })
                .on_exit(move |_| {
                    exit.set(None);
                })
                .into()
        });
        let content = Column::new([self.head(shown, theme), Expanded::new(chart).into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let content = tile(theme, Shape::Wide, content);
        let (name, value) = self.points.get(shown).cloned().unwrap_or_default();
        let value = format!("{name}, {}", (self.write)(value));
        let (up, down, keys) = (pointed.clone(), pointed.clone(), pointed.clone());
        Pressable::new(self.title.clone(), move |_, _| {
            ExcludeSemantics::new(content.clone()).into()
        })
        .radius(theme.radius * 2.5)
        .on_key(move |event| {
            let to = match event.code {
                Code::ArrowLeft => shown.saturating_sub(1),
                Code::ArrowRight => (shown + 1).min(last),
                _ => return false,
            };
            keys.set(Some(to));
            true
        })
        .semantics(move |semantics| {
            let (up, down) = (up.clone(), down.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(value.clone())
                .on_increase(move || {
                    up.set(Some((shown + 1).min(last)));
                })
                .on_decrease(move || {
                    down.set(Some(shown.saturating_sub(1)));
                })
        })
        .into()
    }
}

impl From<NetWorth> for Widget {
    fn from(value: NetWorth) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |pointed, context| value.build(pointed, &Theme::of(context)),
        )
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
