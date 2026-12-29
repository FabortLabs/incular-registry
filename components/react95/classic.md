# Classic

The palette and bevelled edges the React95 components share.

```sh
cargo incular add react95/classic
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## ui/react95/classic.rs

```rust
//! The palette and bevelled edges the React95 components share.

use super::super::{
    drawing::{behind, bounds},
    theme::{Theme, hex},
};
use incular::prelude::*;

/// How wide a bevel is: two lines of 2.
pub const BEVEL: f32 = 4.0;

/// Edit these to change the look of the whole group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Classic {
    /// The material that windows and buttons are made of.
    pub face: Color,
    pub text: Color,
    pub disabled: Color,
    /// The edges, from the most lit to the most shaded.
    pub lightest: Color,
    pub light: Color,
    pub dark: Color,
    pub darkest: Color,
    /// The inside of fields and checkboxes.
    pub canvas: Color,
    /// Title bars and progress, with white text.
    pub title: Color,
    pub title_text: Color,
    /// The title bar of a window that is not in use.
    pub idle_title: Color,
    pub idle_title_text: Color,
}

impl Classic {
    #[must_use]
    pub fn of(theme: &Theme) -> Self {
        if theme.foreground.red > theme.background.red {
            Self {
                face: hex(0x3a_3c_45),
                text: hex(0xfe_fe_fe),
                disabled: hex(0x9a_9c_a6),
                lightest: hex(0x80_83_91),
                light: hex(0x55_58_66),
                dark: hex(0x22_23_29),
                darkest: Color::BLACK,
                canvas: hex(0x17_18_1d),
                title: hex(0x2a_2a_b8),
                title_text: hex(0xfe_fe_fe),
                idle_title: hex(0x22_23_29),
                idle_title_text: hex(0xb4_b6_be),
            }
        } else {
            Self {
                face: hex(0xc6_c6_c6),
                text: hex(0x0a_0a_0a),
                disabled: hex(0x6e_6e_6e),
                lightest: hex(0xfe_fe_fe),
                light: hex(0xdf_df_df),
                dark: hex(0x84_85_84),
                darkest: hex(0x0a_0a_0a),
                canvas: Color::WHITE,
                title: hex(0x06_00_84),
                title_text: hex(0xfe_fe_fe),
                idle_title: hex(0x6b_65_6b),
                idle_title_text: hex(0xfe_fe_fe),
            }
        }
    }

    /// `theme` with this material behind the text, for what a window holds.
    #[must_use]
    pub fn theme(&self, theme: &Theme) -> Theme {
        Theme {
            background: self.face,
            foreground: self.text,
            radius: 0.0,
            ..*theme
        }
    }

    /// The colours of an edge from the outside in, first those facing the
    /// light at the top left, then those away from it.
    const fn edge(&self, edge: Edge) -> [[Color; 2]; 2] {
        match edge {
            Edge::Button => [[self.lightest, self.light], [self.darkest, self.dark]],
            Edge::Pressed => [[self.darkest, self.dark], [self.lightest, self.light]],
            Edge::Window => [[self.light, self.lightest], [self.darkest, self.dark]],
            Edge::Field => [[self.dark, self.darkest], [self.lightest, self.light]],
            Edge::Etched => [[self.dark, self.lightest], [self.lightest, self.dark]],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edge {
    /// Stands out.
    Button,
    /// Pushed in.
    Pressed,
    Window,
    /// Cut into the surface.
    Field,
    /// A groove around content.
    Etched,
}

#[derive(PartialEq)]
struct Bevel {
    fill: Color,
    edge: [[Color; 2]; 2],
    open: bool,
}

/// Puts `child` in a filled box with an edge, which adds [`BEVEL`] around it.
#[must_use]
pub fn bevel(classic: &Classic, edge: Edge, fill: Color, child: impl Into<Widget>) -> Widget {
    behind(
        Padding::new(EdgeInsets::all(BEVEL), child),
        Bevel {
            fill,
            edge: classic.edge(edge),
            open: false,
        },
        draw,
    )
}

/// A raised box without an edge below, like the tab of a file.
#[must_use]
pub fn flap(classic: &Classic, child: impl Into<Widget>) -> Widget {
    behind(
        Padding::new(EdgeInsets::only(BEVEL, BEVEL, BEVEL, 0.0), child),
        Bevel {
            fill: classic.face,
            edge: classic.edge(Edge::Button),
            open: true,
        },
        draw,
    )
}

fn draw(bevel: &Bevel, canvas: &mut Canvas, size: Size) {
    const LINE: f32 = BEVEL / 2.0;
    let mut block = |rect: Rect, color: Color| {
        canvas.draw_rect(rect, &Paint::new().color(color).anti_alias(false));
    };
    block(bounds(size, 0.0), bevel.fill);
    let [lit, shaded] = bevel.edge;
    for (inset, lit, shaded) in [(0.0, lit[0], shaded[0]), (LINE, lit[1], shaded[1])] {
        let (width, height) = (
            2.0f32.mul_add(-inset, size.width).max(LINE),
            if bevel.open {
                size.height - inset
            } else {
                2.0f32.mul_add(-inset, size.height).max(LINE)
            },
        );
        let line = |x: f32, y: f32, width: f32, height: f32| {
            Rect::from_origin_size(Offset::new(x, y), Size::new(width, height))
        };
        block(line(inset, inset, width, LINE), lit);
        block(line(inset, inset, LINE, height), lit);
        block(line(inset + width - LINE, inset, LINE, height), shaded);
        if !bevel.open {
            block(line(inset, inset + height - LINE, width, LINE), shaded);
        }
    }
}

// Adapted from React95, <https://github.com/arturbien/React95>, under the MIT License:
//
// Copyright (c) 2019 Artur Bień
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
