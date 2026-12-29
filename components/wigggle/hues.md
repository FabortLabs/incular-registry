# Hues

The colours of the parts of a tile, and of what goes up or down.

```sh
cargo incular add wigggle/hues
```

- Works with incular 0.1.6
- Also adds: theme

## ui/wigggle/hues.rs

```rust
//! The colours of the parts of a tile, and of what goes up or down.

use super::super::theme::{Theme, hex};
use incular::prelude::*;

/// The colour of part `index`. They stay apart for the colour-blind, and
/// come round again after six.
#[must_use]
pub const fn hue(index: usize) -> Color {
    match index % 6 {
        0 => hex(0x003b_82f6),
        1 => hex(0x00f5_9e0b),
        2 => hex(0x0010_b981),
        3 => hex(0x00ec_4899),
        4 => hex(0x008b_5cf6),
        _ => hex(0x0006_b6d4),
    }
}

/// Green for what went up and red for what went down, readable on a card.
#[must_use]
pub fn trend(theme: &Theme, change: f64) -> Color {
    if change < 0.0 {
        theme.destructive_text()
    } else if theme.card_foreground.red > theme.card.red {
        hex(0x004a_de80)
    } else {
        hex(0x0015_803d)
    }
}

/// A change in percent with its sign, such as `+1.24 %`.
#[must_use]
pub fn percent(change: f64) -> String {
    // What rounds to nothing has no sign.
    let change = if change.abs() < 0.005 { 0.0 } else { change };
    let sign = if change > 0.0 { "+" } else { "" };
    format!("{sign}{change:.2} %")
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
