# Banner

A strip across the top of a window with news and an action.

```sh
cargo incular add kibo/banner
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::kibo::banner::Banner;
use incular::prelude::*;

pub fn preview() -> Widget {
    let visible = Signal::new(true);
    Banner::new(visible, "Version 2 is out.")
        .action("Read more", || {})
        .inset(true)
        .into()
}
```

## ui/kibo/banner.rs

```rust
//! A strip across the top of a window with news and an action.

use super::super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    theme::{Theme, mix},
};
use incular::prelude::*;
use std::rc::Rc;

/// Shown while its signal is true; closing it sets the signal to false.
#[derive(Clone)]
pub struct Banner {
    visible: Signal<bool>,
    title: String,
    action: Option<(String, Rc<dyn Fn()>)>,
    inset: bool,
}

impl Banner {
    #[must_use]
    pub fn new(visible: Signal<bool>, title: impl Into<String>) -> Self {
        Self {
            visible,
            title: title.into(),
            action: None,
            inset: false,
        }
    }

    /// Adds a button.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, callback: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(callback)));
        self
    }

    /// Rounds the corners, for a banner that does not touch the window's edge.
    #[must_use]
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        if !self.visible.get() {
            return SizedBox::shrink().into();
        }
        let mut children: Vec<Widget> = vec![
            Expanded::new(
                Text::new(self.title.clone()).style(Theme::text(theme.primary_foreground)),
            )
            .into(),
        ];
        if let Some((label, callback)) = &self.action {
            let (text, callback) = (label.clone(), callback.clone());
            children.push(
                Pressable::new(label.clone(), move |theme, state| {
                    action(theme, &text, state)
                })
                .on_press(move || callback())
                .into(),
            );
        }
        let visible = self.visible.clone();
        children.push(
            Pressable::new("Close", |theme, state| {
                Container::new()
                    .width(28.0)
                    .height(28.0)
                    .alignment(Alignment::CENTER)
                    .decoration(rounded(theme, wash(theme, state)))
                    .child(icon(Glyph::Close, 16.0, theme.primary_foreground))
                    .into()
            })
            .on_press(move || {
                visible.set(false);
            })
            .into(),
        );
        let radius = if self.inset { theme.radius } else { 0.0 };
        let bar = Container::new()
            .padding(EdgeInsets::only(16.0, 8.0, 8.0, 8.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.primary)
                    .border_radius(BorderRadius::circular(radius)),
            )
            .child(Row::new(children).spacing(8.0));
        Semantics::new(bar)
            .container(true)
            .explicit_child_nodes(true)
            .role(SemanticRole::Status)
            .label(self.title.clone())
            .into()
    }
}

fn wash(theme: &Theme, state: Interaction) -> Color {
    let percent = match (state.pressed, state.hovered) {
        (true, _) => 25,
        (false, true) => 15,
        (false, false) => 0,
    };
    mix(theme.primary, theme.primary_foreground, percent)
}

fn rounded(theme: &Theme, color: Color) -> BoxDecoration {
    BoxDecoration::new()
        .color(color)
        .border_radius(BorderRadius::circular(theme.radius - 2.0))
}

fn action(theme: &Theme, label: &str, state: Interaction) -> Widget {
    Container::new()
        .height(28.0)
        .padding(EdgeInsets::symmetric(10.0, 0.0))
        .decoration(
            rounded(theme, wash(theme, state)).border(Border::new(1.0, theme.primary_foreground)),
        )
        .child(
            Row::new([Text::new(label)
                .style(Theme::small(theme.primary_foreground).font_weight(FontWeight::MEDIUM))
                .max_lines(Some(1))])
            .main_axis_size(MainAxisSize::Min),
        )
        .into()
}

impl From<Banner> for Widget {
    fn from(value: Banner) -> Self {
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
