# Safari

A browser window that frames a screenshot or a live widget.

```sh
cargo incular add magicui/safari
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::magicui::{dot_pattern::DotPattern, safari::Safari};
use incular::prelude::*;

pub fn preview() -> Widget {
    let page = SizedBox::new().height(180.0).child(DotPattern::new());
    Safari::new("example.com", page).into()
}
```

## ui/magicui/safari.rs

```rust
//! A browser window that frames a screenshot or a live widget.

use super::super::{
    drawing::drawing,
    theme::{Theme, hex},
};
use incular::prelude::*;

#[derive(Clone)]
pub struct Safari {
    address: String,
    child: Widget,
}

impl Safari {
    /// `address` is shown in the address bar.
    #[must_use]
    pub fn new(address: impl Into<String>, child: impl Into<Widget>) -> Self {
        Self {
            address: address.into(),
            child: child.into(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let radius = BorderRadius::circular(theme.radius + 2.0);
        let address = Container::new()
            .height(24.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(
                Text::new(self.address.clone())
                    .style(Theme::small(theme.muted_foreground))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            );
        let bar = Container::new()
            .height(40.0)
            .padding(EdgeInsets::symmetric(14.0, 0.0))
            .color(theme.muted)
            .child(
                Row::new([
                    drawing(Size::new(52.0, 12.0), (), |(), canvas, _| lights(canvas)),
                    Expanded::new(address).into(),
                    // Keeps the address in the middle of the window.
                    SizedBox::new().width(52.0).into(),
                ])
                .spacing(16.0),
            );
        let content = Column::new([Widget::from(bar), self.child.clone()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(radius)
                    .box_shadow(Theme::elevation()),
            )
            .child(ClipRRect::new(radius, content))
            .into()
    }
}

/// The three window buttons.
fn lights(canvas: &mut Canvas) {
    let colors = [hex(0xff_5f_57), hex(0xfe_bc_2e), hex(0x28_c8_40)];
    for (color, x) in colors.into_iter().zip([6.0, 26.0, 46.0]) {
        canvas.draw_circle(Offset::new(x, 6.0), 6.0, &Paint::new().color(color));
    }
}

impl From<Safari> for Widget {
    fn from(value: Safari) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
