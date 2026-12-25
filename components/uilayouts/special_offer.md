# Special offer

A banner for a sale: what it is, the code for it and the time that is left.

```sh
cargo incular add uilayouts/special_offer
```

- Works with incular 0.1.6
- Also adds: clipboard, drawing, pressable, theme, uilayouts/flip_countdown

## Usage

```rust
use crate::ui::{date::Date, now::now, uilayouts::special_offer::SpecialOffer};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    now(|now| {
        let today = now.date();
        let new_year = Date::new(today.year() + 1, 1, 1).unwrap_or(today);
        let midnight = i64::from(today.days_until(new_year)) * 86_400;
        let left = midnight - now.local().rem_euclid(86_400);
        let left = Duration::from_secs(u64::try_from(left).unwrap_or(0));
        SpecialOffer::new(
            "30 % off every lamp",
            "Until the new year, with this code:",
            left,
        )
        .code("LONGNIGHTS")
        .into()
    })
}
```

## Examples

### Over

```rust
use crate::ui::uilayouts::special_offer::SpecialOffer;
use incular::prelude::*;
use std::time::Duration;

pub fn over() -> Widget {
    SpecialOffer::new("30 % off every lamp", "Until the new year", Duration::ZERO)
        .over("The sale is over. See you next winter.")
        .into()
}
```

## ui/uilayouts/special_offer.rs

```rust
//! A banner for a sale: what it is, the code for it and the time that is left.

use super::{
    super::{
        clipboard::Clipboard,
        drawing::fade,
        pressable::Pressable,
        theme::{Theme, hex},
    },
    flip_countdown::FlipCountdown,
};
use incular::{prelude::*, widgets::BuildContext};
use std::time::Duration;

/// Build it again every second with the time that is left. Without any, it
/// says that the sale is over. It is as wide as its parent.
#[derive(Clone, Debug)]
pub struct SpecialOffer {
    title: String,
    text: String,
    code: Option<String>,
    left: Duration,
    over: String,
}

impl SpecialOffer {
    #[must_use]
    pub fn new(title: impl Into<String>, text: impl Into<String>, left: Duration) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            code: None,
            left,
            over: "The sale is over".into(),
        }
    }

    /// Shows `code`, and copies it when it is pressed.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// What it says afterwards.
    #[must_use]
    pub fn over(mut self, over: impl Into<String>) -> Self {
        self.over = over.into();
        self
    }

    fn build(&self, copied: &Signal<bool>, context: &BuildContext<'_>) -> Widget {
        let title = |text: &str| {
            Text::new(text.to_string())
                .style(
                    Theme::title(Color::WHITE)
                        .font_size(24.0)
                        .line_height_absolute(30.0),
                )
                .align(TextAlign::Center)
        };
        let mut parts: Vec<Widget> = Vec::new();
        if self.left.is_zero() {
            parts.push(title(&self.over).into());
        } else {
            parts.push(title(&self.title).into());
            let text = Text::new(self.text.clone())
                .style(Theme::text(hex(0xd4_d4_d8)))
                .align(TextAlign::Center);
            parts.push(text.into());
            if let Some(code) = &self.code {
                parts.push(chip(code, copied, &Clipboard::of(context)));
            }
            parts.push(SizedBox::new().height(8.0).into());
            // Its cards are dark whatever the theme is.
            parts.push(Theme::dark().scope(FlipCountdown::new(self.title.clone(), self.left)));
        }
        let glow = LinearGradient::new(
            Offset::ZERO,
            Offset::new(480.0, 0.0),
            GradientStops::even(&[hex(0x02_06_17), hex(0x43_14_07), hex(0x02_06_17)]),
        );
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
        let banner = Container::new()
            .width(f32::INFINITY)
            .padding(EdgeInsets::symmetric(20.0, 32.0))
            .background(glow)
            .child(parts);
        ClipRRect::new(Theme::of(context).radius * 1.5, banner).into()
    }
}

/// The code, which a press copies.
fn chip(code: &str, copied: &Signal<bool>, clipboard: &Clipboard) -> Widget {
    const LIGHT: Color = Color::rgba(251, 146, 60, 255);
    let done = copied.get();
    let (shown, text) = (code.to_string(), code.to_string());
    let (copied, clipboard) = (copied.clone(), clipboard.clone());
    let label = if done { "Copied" } else { "Copy" };
    Pressable::new(format!("{label} {code}"), move |_, state| {
        let code = Text::new(shown.clone()).style(Theme::mono(Theme::label(LIGHT)));
        let note = Text::new(label).style(Theme::small(Color::WHITE));
        let parts = Row::new([code, note])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0);
        let back = if state.hovered { 0.24 } else { 0.12 };
        Container::new()
            .padding(EdgeInsets::symmetric(14.0, 8.0))
            .decoration(
                BoxDecoration::new()
                    .color(fade(LIGHT, back))
                    .border(Border::new(1.0, fade(LIGHT, 0.5)))
                    .border_radius(BorderRadius::circular(8.0)),
            )
            .child(parts)
            .into()
    })
    .radius(8.0)
    .on_press(move || {
        copied.set(clipboard.write(&text));
    })
    .into()
}

impl From<SpecialOffer> for Widget {
    fn from(value: SpecialOffer) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |copied, context| value.build(copied, context),
        )
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
