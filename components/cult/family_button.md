# Family button

A round button that unfolds into a small panel.

```sh
cargo incular add cult/family_button
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::cult::family_button::FamilyButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    FamilyButton::new("Notes", || {
        Text::new("Buy milk, call the plumber, and water the plants.").into()
    })
    .into()
}
```

## ui/cult/family_button.rs

```rust
//! A round button that unfolds into a small panel.

use super::super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{config::Clip, prelude::*, widgets::DefaultTextStyle};
use std::{rc::Rc, time::Duration};

/// It is dark in every theme.
#[derive(Clone)]
pub struct FamilyButton {
    label: String,
    size: [f32; 2],
    content: Rc<dyn Fn() -> Widget>,
}

impl FamilyButton {
    /// `label` says what unfolds. `content` is built once it is open; text in
    /// there is white by default.
    #[must_use]
    pub fn new(label: impl Into<String>, content: impl Fn() -> Widget + 'static) -> Self {
        Self {
            label: label.into(),
            size: [220.0, 180.0],
            content: Rc::new(content),
        }
    }

    /// The width of the panel and the height of its content.
    #[must_use]
    pub const fn size(mut self, width: f32, height: f32) -> Self {
        self.size = [width, height];
        self
    }

    fn build(&self, open: &Signal<bool>) -> Widget {
        const CLOSED: f32 = 64.0;
        const TOGGLE: f32 = 44.0;
        let (is_open, signal, keys) = (open.get(), open.clone(), open.clone());
        let toggle = Pressable::new(self.label.clone(), move |_, state| {
            let face = if state.hovered {
                hex(0xff_ff_ff)
            } else {
                hex(0xe5_e5_e5)
            };
            let glyph = if is_open { Glyph::Close } else { Glyph::Plus };
            Container::new()
                .width(TOGGLE)
                .height(TOGGLE)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(face)
                        .border_radius(BorderRadius::circular(TOGGLE / 2.0)),
                )
                .child(icon(glyph, 22.0, hex(0x17_17_17)))
                .into()
        })
        .radius(TOGGLE / 2.0)
        .semantics(move |semantics| semantics.expanded(is_open))
        .on_press(move || {
            signal.set(!is_open);
        })
        .on_key(move |event| {
            let close = is_open && event.code == Code::Escape;
            if close {
                keys.set(false);
            }
            close
        });
        let content: Widget = if is_open {
            Padding::new(
                EdgeInsets::all(8.0),
                DefaultTextStyle::new(Theme::text(Color::WHITE), (self.content)()),
            )
            .into()
        } else {
            SizedBox::shrink().into()
        };
        let [width, height] = if is_open {
            [self.size[0], self.size[1] + CLOSED]
        } else {
            [CLOSED; 2]
        };
        // The toggle stays the same widget, so it keeps its focus.
        let inside = Column::new([
            Widget::from(Expanded::new(content)),
            Center::new(toggle).height_factor(1.0).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        AnimatedContainer::new(Duration::from_millis(250))
            .width(width)
            .height(height)
            // Less the border.
            .padding(EdgeInsets::all((CLOSED - TOGGLE) / 2.0 - 1.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x17_17_17))
                    .border(Border::new(1.0, hex(0x40_40_40)))
                    .border_radius(BorderRadius::circular(22.0))
                    .box_shadow(Theme::elevation()),
            )
            .clip_behavior(Clip::AntiAlias)
            .child(inside)
            .into()
    }
}

impl From<FamilyButton> for Widget {
    fn from(value: FamilyButton) -> Self {
        Self::with_mounted_value(|| Signal::new(false), move |open, _| value.build(open))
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
