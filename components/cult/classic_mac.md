# Classic mac

An early all-in-one computer, with something of yours on its screen.

```sh
cargo incular add cult/classic_mac
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::{cult::classic_mac::ClassicMac, theme::{Theme, hex}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let screen = Builder::new(|_| {
        let hello = Text::new("hello.").style(Theme::title(hex(0x1b_1a_17)).font_size(34.0));
        Container::new()
            .color(hex(0xe9_ec_e4))
            .alignment(Alignment::CENTER)
            .child(hello)
            .into()
    });
    ClassicMac::new("The word hello", screen).into()
}
```

## ui/cult/classic_mac.rs

```rust
//! An early all-in-one computer, with something of yours on its screen.

use super::super::{
    drawing::{fade, filling},
    theme::hex,
};
use incular::{painting::CornerRadii, prelude::*};

/// The content of the screen is 176 wide and 132 high, times `scale`.
#[derive(Clone)]
pub struct ClassicMac {
    label: String,
    screen: Widget,
    scale: f32,
}

impl ClassicMac {
    /// `label` says what is on the screen, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, screen: impl Into<Widget>) -> Self {
        Self {
            label: label.into(),
            screen: screen.into(),
            scale: 1.0,
        }
    }

    #[must_use]
    pub const fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

const SIZE: Size = Size {
    width: 240.0,
    height: 304.0,
};

/// A part of the case, in the size of the original drawing.
fn part(canvas: &mut Canvas, scale: f32, area: [f32; 4], corner: f32, color: Color) {
    let [left, top, width, height] = area.map(|length| length * scale);
    let area = Rect::from_origin_size(Offset::new(left, top), Size::new(width, height));
    let area = RRect::new(area, CornerRadii::uniform(corner * scale));
    canvas.draw_rrect(area, &Paint::new().color(color));
}

fn draw(&[light, case, dark]: &[Color; 3], canvas: &mut Canvas, size: Size) {
    let scale = size.width / SIZE.width;
    let mut part = |area, corner, color| part(canvas, scale, area, corner, color);
    // The foot, the case with its light edge, and the frame of the screen.
    part([14.0, 262.0, 212.0, 42.0], 6.0, hex(0xb8_af_98));
    part([0.0, 0.0, 240.0, 272.0], 14.0, dark);
    part([1.0, 1.0, 238.0, 270.0], 13.0, light);
    part([3.0, 4.0, 234.0, 266.0], 11.0, case);
    part([18.0, 18.0, 204.0, 164.0], 14.0, hex(0xb3_aa_94));
    part([20.0, 21.0, 200.0, 161.0], 12.0, hex(0xc9_c1_ab));
    part([28.0, 28.0, 184.0, 144.0], 12.0, hex(0x1b_1a_17));
    // The slot of the drive, and the badge.
    part([120.0, 214.0, 96.0, 7.0], 2.0, dark);
    part([122.0, 216.0, 92.0, 3.0], 1.0, hex(0x26_24_1f));
    part([148.0, 211.0, 40.0, 13.0], 3.0, fade(dark, 0.45));
    part([24.0, 210.0, 15.0, 15.0], 3.0, fade(dark, 0.6));
    for (stripe, color) in (0_u8..).zip([0x5f_b8_4a, 0xf5_b8_2e, 0xe0_4a_3f, 0x3a_8f_d6]) {
        let top = f32::from(stripe).mul_add(2.6, 212.4);
        part([26.0, top, 11.0, 2.6], 0.0, hex(color));
    }
}

impl From<ClassicMac> for Widget {
    fn from(value: ClassicMac) -> Self {
        let scale = value.scale;
        let screen = ClipRRect::new(8.0 * scale, value.screen);
        let colors = [0xef_e9_da, 0xdd_d5_c0, 0x8f_88_76].map(hex);
        let mac = Stack::new([
            Self::from(Positioned::fill(filling(colors, draw))),
            Positioned::new(screen)
                .left(32.0 * scale)
                .top(34.0 * scale)
                .width(176.0 * scale)
                .height(132.0 * scale)
                .into(),
        ]);
        let mac = SizedBox::new()
            .width(SIZE.width * scale)
            .height(SIZE.height * scale)
            .child(mac);
        Semantics::new(mac)
            .role(SemanticRole::Group)
            .label(value.label)
            .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
