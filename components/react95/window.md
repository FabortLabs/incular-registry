# Window

A window with a title bar, for panels, dialogs and whole apps.

```sh
cargo incular add react95/window
```

- Works with incular 0.1.6
- Also adds: icon, pressable, react95/classic, theme

## Usage

```rust
use crate::ui::react95::window::Window;
use incular::prelude::*;

pub fn preview() -> Widget {
    Window::new("My computer", Text::new("2 drives, 1 printer"))
        .status("3 items")
        .on_close(|| {})
        .into()
}
```

## Examples

### Inactive

Behind another window, its title is grey.

```rust
use crate::ui::react95::window::Window;
use incular::prelude::*;

pub fn inactive() -> Widget {
    Window::new("Recycle bin", Text::new("Empty"))
        .active(false)
        .on_close(|| {})
        .into()
}
```

## ui/react95/window.rs

```rust
//! A window with a title bar, for panels, dialogs and whole apps.

use super::{
    super::{
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::Theme,
    },
    classic::{Classic, Edge, bevel},
};
use incular::{prelude::*, widgets::DefaultTextStyle};
use std::rc::Rc;

/// As wide as its parent. What it holds gets a [`Theme`] with the window's
/// colours.
#[derive(Clone)]
pub struct Window {
    title: String,
    child: Widget,
    active: bool,
    status: Option<String>,
    on_close: Option<Rc<dyn Fn()>>,
}

impl Window {
    #[must_use]
    pub fn new(title: impl Into<String>, child: impl Into<Widget>) -> Self {
        Self {
            title: title.into(),
            child: child.into(),
            active: true,
            status: None,
            on_close: None,
        }
    }

    /// Whether the title bar has the colour of the window in use.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// A line of text in a bar at the bottom.
    #[must_use]
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Adds a button that closes the window, which is up to `callback`.
    #[must_use]
    pub fn on_close(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_close = Some(Rc::new(callback));
        self
    }

    fn title_bar(&self, classic: &Classic) -> Widget {
        let (fill, color) = if self.active {
            (classic.title, classic.title_text)
        } else {
            (classic.idle_title, classic.idle_title_text)
        };
        let title = Text::new(self.title.clone())
            .style(Theme::text(color).font_weight(FontWeight::BOLD))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let mut parts: Vec<Widget> = vec![Expanded::new(title).into()];
        parts.extend(self.on_close.clone().map(|on_close| {
            Pressable::new("Close", |theme, state| {
                let classic = Classic::of(theme);
                let edge = if state.pressed {
                    Edge::Pressed
                } else {
                    Edge::Button
                };
                let mark = SizedBox::new()
                    .width(18.0)
                    .height(16.0)
                    .child(Center::new(icon(Glyph::Close, 14.0, classic.text)));
                bevel(&classic, edge, classic.face, mark)
            })
            .radius(0.0)
            .on_press(move || on_close())
            .into()
        }));
        Container::new()
            .height(32.0)
            .padding(EdgeInsets::only(8.0, 0.0, 4.0, 0.0))
            .color(fill)
            .child(Row::new(parts).spacing(8.0))
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let classic = Classic::of(theme);
        let text = DefaultTextStyle::new(Theme::text(classic.text), self.child.clone());
        let content = classic
            .theme(theme)
            .provide(Padding::new(EdgeInsets::all(16.0), text));
        let mut parts = vec![self.title_bar(&classic), content];
        parts.extend(self.status.clone().map(|status| {
            let text = Text::new(status)
                .style(Theme::small(classic.text))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            bevel(
                &classic,
                Edge::Field,
                classic.face,
                Padding::new(EdgeInsets::symmetric(6.0, 2.0), text),
            )
        }));
        let window = bevel(
            &classic,
            Edge::Window,
            classic.face,
            Padding::new(
                EdgeInsets::all(2.0),
                Column::new(parts)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch),
            ),
        );
        Semantics::new(window)
            .role(SemanticRole::Group)
            .label(self.title.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<Window> for Widget {
    fn from(value: Window) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
