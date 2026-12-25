# Expandable screen

A button that grows until it fills the window.

```sh
cargo incular add cult/expandable_screen
```

- Works with incular 0.1.6
- Also adds: button, icon, modal, motion, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::{cult::expandable_screen::ExpandableScreen, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    ExpandableScreen::new("Book a call", Signal::new(false), || {
        Builder::new(|context| {
            let theme = Theme::of(context);
            Column::new([
                Text::new("Let us talk").style(Theme::title(theme.foreground).font_size(32.0)),
                Text::new("Half an hour, no slides. Tell us what you would like to build.")
                    .style(Theme::text(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
        })
        .into()
    })
    .into()
}
```

## ui/cult/expandable_screen.rs

```rust
//! A button that grows until it fills the window.

use super::super::{
    button::Button,
    icon::{Glyph, icon},
    modal::Modal,
    motion::glide,
    pressable::Pressable,
    scroll_area::ScrollArea,
    theme::{Theme, mix},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// Escape and the button in the corner make it small again.
#[derive(Clone)]
pub struct ExpandableScreen {
    label: String,
    open: Signal<bool>,
    content: Rc<dyn Fn() -> Widget>,
}

impl ExpandableScreen {
    /// `label` is on the button and names the screen.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        open: Signal<bool>,
        content: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            open,
            content: Rc::new(content),
        }
    }

    fn screen(&self, theme: Theme, window: Size) -> Widget {
        let open = self.open.clone();
        let close = Pressable::new("Close", |theme, _| {
            let cross = icon(Glyph::Close, 20.0, theme.primary_foreground);
            Padding::new(EdgeInsets::all(8.0), cross).into()
        })
        .on_press(move || {
            open.set(false);
        });
        let inside = Theme {
            foreground: theme.primary_foreground,
            muted_foreground: mix(theme.primary_foreground, theme.primary, 25),
            background: theme.primary,
            ..theme
        };
        let content = inside.provide(ScrollArea::new(Padding::new(
            EdgeInsets::all(32.0),
            (self.content)(),
        )));
        glide(0.0, 1.0, Duration::from_millis(300), move |grown: f32| {
            // From about the size of the button to the window.
            let part = |small: f32, large: f32| (large - small).mul_add(grown, small);
            let screen = Container::new()
                .width(part(140.0, window.width).min(window.width))
                .height(part(40.0, window.height).min(window.height))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.primary)
                        .border_radius(BorderRadius::circular(20.0 * (1.0 - grown))),
                )
                .child(SizedBox::expand());
            // What is on it comes once there is room.
            let shown = ((grown - 0.6) / 0.4).clamp(0.0, 1.0);
            let inside = Stack::new([
                Widget::from(Positioned::fill(content.clone())),
                Positioned::new(close.clone()).right(16.0).top(16.0).into(),
            ]);
            let inside = SizedBox::new()
                .width(window.width)
                .height(window.height)
                .child(Opacity::new(shown, inside));
            Stack::new([Widget::from(screen), inside.into()])
                .alignment(Alignment::CENTER)
                .into()
        })
    }
}

impl From<ExpandableScreen> for Widget {
    fn from(value: ExpandableScreen) -> Self {
        let press = value.open.clone();
        let button = Button::new(value.label.clone()).on_press(move || {
            press.set(true);
        });
        let (label, open) = (value.label.clone(), value.open.clone());
        let screen = Modal::new(label, open, move |context, window| {
            value.screen(Theme::of(context), window)
        });
        Stack::new([Self::from(button), screen.into()]).into()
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
