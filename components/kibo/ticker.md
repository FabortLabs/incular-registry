# Ticker

A share price with its change.

```sh
cargo incular add kibo/ticker
```

- Works with incular 0.1.6
- Also adds: icon, theme

## Usage

```rust
use crate::ui::kibo::ticker::Ticker;
use incular::prelude::*;

pub fn preview() -> Widget {
    Ticker::new("ACME", "$175.41", 2.13).into()
}
```

## Examples

### Falling

```rust
use crate::ui::kibo::ticker::Ticker;
use incular::prelude::*;

pub fn falling() -> Widget {
    Ticker::new("INIT", "€18.02", -5.8).into()
}
```

## ui/kibo/ticker.rs

```rust
//! A share price with its change.

use super::super::{
    icon::{Glyph, icon},
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Debug)]
pub struct Ticker {
    symbol: String,
    price: String,
    change: f32,
}

impl Ticker {
    /// `price` is shown as given, so format it for its currency. `change` is
    /// in percent.
    #[must_use]
    pub fn new(symbol: impl Into<String>, price: impl Into<String>, change: f32) -> Self {
        Self {
            symbol: symbol.into(),
            price: price.into(),
            change,
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rises = self.change >= 0.0;
        let color = tone(theme, rises);
        let change = format!("{:.2}%", self.change.abs());
        let arrow = Transform::rotation(
            if rises { std::f32::consts::PI } else { 0.0 },
            icon(Glyph::ChevronDown, 14.0, color),
        );
        let text = |text: &str, style: TextStyle| -> Widget {
            Text::new(text).style(style).max_lines(Some(1)).into()
        };
        let row = Row::new([
            text(&self.symbol, Theme::label(theme.foreground)),
            text(&self.price, Theme::text(theme.muted_foreground)),
            Row::new([arrow.into(), text(&change, Theme::text(color))])
                .main_axis_size(MainAxisSize::Min)
                .spacing(2.0)
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
        let direction = if rises { "up" } else { "down" };
        Semantics::new(ExcludeSemantics::new(row))
            .label(format!(
                "{} {}, {direction} {change}",
                self.symbol, self.price
            ))
            .into()
    }
}

/// Green or red, made readable on the theme's background.
fn tone(theme: &Theme, rises: bool) -> Color {
    let color = if rises {
        hex(0x05_96_69)
    } else {
        hex(0xdc_26_26)
    };
    mix(color, theme.foreground, 30)
}

impl From<Ticker> for Widget {
    fn from(value: Ticker) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
