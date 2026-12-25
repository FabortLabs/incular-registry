# Group box

A groove around controls that belong together, with a title in it.

```sh
cargo incular add react95/group_box
```

- Works with incular 0.1.6
- Also adds: react95/classic, theme

## Usage

```rust
use crate::ui::react95::{checkbox::Checkbox, group_box::GroupBox, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let sounds = Column::new([
        Checkbox::new("Play a sound at start", Signal::new(true)),
        Checkbox::new("Play a sound for errors", Signal::new(false)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(4.0);
    Window::new("Settings", GroupBox::new("Sounds", sounds)).into()
}
```

## ui/react95/group_box.rs

```rust
//! A groove around controls that belong together, with a title in it.

use super::{
    super::theme::Theme,
    classic::{Classic, Edge, bevel},
};
use incular::{config::StackFit, prelude::*, widgets::ExcludeSemantics};

/// Put it on the material of a [`Window`](super::window::Window).
#[derive(Clone)]
pub struct GroupBox {
    title: String,
    child: Widget,
}

impl GroupBox {
    #[must_use]
    pub fn new(title: impl Into<String>, child: impl Into<Widget>) -> Self {
        Self {
            title: title.into(),
            child: child.into(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        const TITLE: f32 = 20.0;
        let classic = Classic::of(theme);
        let frame = bevel(
            &classic,
            Edge::Etched,
            classic.face,
            Padding::new(EdgeInsets::only(12.0, 16.0, 12.0, 12.0), self.child.clone()),
        );
        let title = Container::new()
            .color(classic.face)
            .padding(EdgeInsets::symmetric(6.0, 0.0))
            .child(
                Text::new(self.title.clone())
                    .style(Theme::text(classic.text))
                    .max_lines(Some(1)),
            );
        let layers: [Widget; 2] = [
            Padding::new(EdgeInsets::only(0.0, TITLE / 2.0 - 2.0, 0.0, 0.0), frame).into(),
            Positioned::new(ExcludeSemantics::new(title))
                .left(10.0)
                .top(0.0)
                .into(),
        ];
        Semantics::new(Stack::new(layers).fit(StackFit::Passthrough))
            .role(SemanticRole::Group)
            .label(self.title.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<GroupBox> for Widget {
    fn from(value: GroupBox) -> Self {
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
