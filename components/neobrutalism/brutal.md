# Brutal

The colours, outline and hard shadow the neobrutalist components share.

```sh
cargo incular add neobrutalism/brutal
```

- Works with incular 0.1.6
- Also adds: theme

## ui/neobrutalism/brutal.rs

```rust
//! The colours, outline and hard shadow the neobrutalist components share.

use super::super::theme::{Theme, hex};
use incular::prelude::*;

/// How far the shadow falls to the right and down.
pub const SHADOW: f32 = 4.0;

/// Edit these to change the look of the whole group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brutal {
    /// The loud colour of buttons and badges, with black text.
    pub main: Color,
    pub main_foreground: Color,
    pub outline: Color,
    pub radius: f32,
}

impl Brutal {
    #[must_use]
    pub fn of(theme: &Theme) -> Self {
        let dark = theme.foreground.red > theme.background.red;
        Self {
            main: hex(0x88_aa_ee),
            main_foreground: Color::BLACK,
            // Pure black would vanish on a dark page.
            outline: if dark { theme.input } else { Color::BLACK },
            radius: 5.0,
        }
    }

    /// `theme` with these colours, for shared parts such as lists that drop
    /// down.
    #[must_use]
    pub const fn theme(&self, theme: &Theme) -> Theme {
        Theme {
            border: self.outline,
            popover: self.main,
            popover_foreground: self.main_foreground,
            accent: Color::WHITE,
            accent_foreground: self.main_foreground,
            radius: self.radius,
            ..*theme
        }
    }

    /// A filled, outlined box whose shadow falls `shadow` away, or none at 0.
    #[must_use]
    pub fn decoration(&self, fill: Color, shadow: f32) -> BoxDecoration {
        let decoration = BoxDecoration::new()
            .color(fill)
            .border(Border::new(2.0, self.outline))
            .border_radius(BorderRadius::circular(self.radius));
        if shadow > 0.0 {
            decoration.box_shadow([BoxShadow::new(
                self.outline,
                Offset::new(shadow, shadow),
                0.0,
                0.0,
            )])
        } else {
            decoration
        }
    }
}

// Adapted from Neobrutalism components, <https://github.com/ekmas/neobrutalism-components>, under the MIT License:
//
// Copyright (c) 2023 Samuel Breznjak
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
