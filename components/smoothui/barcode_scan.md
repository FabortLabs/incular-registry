# Barcode scan

A barcode with a light that sweeps over it, and lifts the bars it reads.

```sh
cargo incular add smoothui/barcode_scan
```

- Works with incular 0.1.6
- Also adds: code_block, drawing, letters, motion, theme

## Usage

```rust
use crate::ui::smoothui::barcode_scan::BarcodeScan;
use incular::prelude::*;

pub fn preview() -> Widget {
    BarcodeScan::new("order 4021", "ORDER-4021").into()
}
```

## Examples

### A long code

The bars become thinner, so that the code fits.

```rust
use crate::ui::smoothui::barcode_scan::BarcodeScan;
use incular::prelude::*;

pub fn long() -> Widget {
    BarcodeScan::new("a parcel", "PKG 7731-2026-EU-0048")
        .size(Size::new(320.0, 64.0))
        .into()
}
```

## ui/smoothui/barcode_scan.rs

```rust
//! A barcode with a light that sweeps over it, and lifts the bars it reads.

use super::super::{
    code_block::code_style,
    drawing::{fade, filling},
    letters::position,
    motion::Looping,
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::time::Duration;

/// Bars that a scanner can read, by the rules of Code 128.
#[derive(Clone, Debug)]
pub struct BarcodeScan {
    code: String,
    label: String,
    size: Size,
}

impl BarcodeScan {
    /// `label` says what the code is for. Only printable ASCII can be in a
    /// `code`: other letters are left out.
    #[must_use]
    pub fn new(label: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            label: label.into(),
            size: Size::new(280.0, 96.0),
        }
    }

    /// The size of the bars. Defaults to 280 by 96.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

/// The widths of the bars and the spaces between them, in turn, of every sign
/// of Code 128: the last two are the start of set B and the end.
const SIGNS: [&str; 105] = [
    "212222", "222122", "222221", "121223", "121322", "131222", "122213", "122312", "132212",
    "221213", "221312", "231212", "112232", "122132", "122231", "113222", "123122", "123221",
    "223211", "221132", "221231", "213212", "223112", "312131", "311222", "321122", "321221",
    "312212", "322112", "322211", "212123", "212321", "232121", "111323", "131123", "131321",
    "112313", "132113", "132311", "211313", "231113", "231311", "112133", "112331", "132131",
    "113123", "113321", "133121", "313121", "211331", "231131", "213113", "213311", "213131",
    "311123", "311321", "331121", "312113", "312311", "332111", "314111", "221411", "431111",
    "111224", "111422", "121124", "121421", "141122", "141221", "112214", "112412", "122114",
    "122411", "142112", "142211", "241211", "221114", "413111", "241112", "134111", "111242",
    "121142", "121241", "114212", "124112", "124211", "411212", "421112", "421211", "212141",
    "214121", "412121", "111143", "111341", "131141", "114113", "114311", "411113", "411311",
    "113141", "114131", "311141", "411131", "211214", "2331112",
];

/// The widths of the bars and the spaces for `code`, a bar first.
#[must_use]
pub fn bars(code: &str) -> Vec<u8> {
    const START: usize = 103;
    // What "start set B" counts in the check digit.
    const START_VALUE: usize = 104;
    let signs = code.bytes().filter(|byte| (b' '..=b'~').contains(byte));
    let signs: Vec<usize> = signs.map(|byte| usize::from(byte - b' ')).collect();
    let sum: usize = signs
        .iter()
        .enumerate()
        .map(|(index, sign)| (index + 1) * sign)
        .sum();
    let check = (START_VALUE + sum) % 103;
    let all = std::iter::once(START)
        .chain(signs)
        .chain([check, START + 1]);
    all.flat_map(|sign| SIGNS[sign].bytes().map(|width| width - b'0'))
        .collect()
}

#[derive(PartialEq)]
struct Bars {
    widths: Vec<u8>,
    /// Where the light is, from 0 to 1.
    light: f32,
    color: Color,
}

fn draw(bars: &Bars, canvas: &mut Canvas, size: Size) {
    let all: f32 = bars.widths.iter().map(|width| f32::from(*width)).sum();
    let unit = size.width / all.max(1.0);
    // From one side to the other, and a little out of both.
    let light = bars.light.mul_add(1.3, -0.15) * size.width;
    let mut x = 0.0;
    for (index, width) in bars.widths.iter().enumerate() {
        let wide = f32::from(*width) * unit;
        if index % 2 == 0 {
            let far = (x + wide / 2.0 - light) / 26.0;
            let near = (-far * far).exp();
            let long = near.mul_add(8.0, size.height - 16.0);
            let bar = Rect::from_origin_size(
                Offset::new(x, near.mul_add(-4.0, 8.0)),
                Size::new(wide, long),
            );
            canvas.draw_rect(bar, &Paint::new().color(bars.color));
        }
        x += wide;
    }
    if (0.0..size.width).contains(&light) {
        for (wide, strong) in [(14.0, 0.12), (6.0, 0.25), (2.0, 0.9)] {
            let line = Rect::from_origin_size(
                Offset::new(light - wide / 2.0, 0.0),
                Size::new(wide, size.height),
            );
            canvas.draw_rect(line, &Paint::new().color(fade(hex(0x00ef_4444), strong)));
        }
    }
}

impl From<BarcodeScan> for Widget {
    fn from(value: BarcodeScan) -> Self {
        let widths = bars(&value.code);
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let widths = widths.clone();
            // A scanner needs dark bars on a light ground.
            let scan = Looping::new(Duration::from_millis(2600), move |light| {
                let bars = Bars {
                    widths: widths.clone(),
                    light,
                    color: Color::BLACK,
                };
                filling(bars, draw)
            });
            let scan = SizedBox::new()
                .width(value.size.width)
                .height(value.size.height)
                .child(scan.still(0.3));
            let count = position(value.code.len()).max(1.0);
            let gap = (value.size.width / count - 9.0).clamp(0.0, 8.0);
            let code = value.code.chars().map(|sign| {
                let style = code_style(hex(0x0052_525b));
                Text::new(sign.to_string()).style(style)
            });
            let code = Row::new(code)
                .main_axis_size(MainAxisSize::Min)
                .spacing(gap);
            let card = Container::new()
                .padding(EdgeInsets::symmetric(20.0, 14.0))
                .decoration(
                    BoxDecoration::new()
                        .color(Color::WHITE)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(
                    Column::new([Self::from(scan), code.into()])
                        .main_axis_size(MainAxisSize::Min)
                        .spacing(6.0),
                );
            Semantics::new(card)
                .role(SemanticRole::Image)
                .label(format!("Barcode of {}", value.label))
                .value(value.code.clone())
                .exclude_semantics(true)
                .into()
        })
        .into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
