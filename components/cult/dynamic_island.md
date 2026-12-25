# Dynamic island

A black pill that grows and shrinks around what it shows.

```sh
cargo incular add cult/dynamic_island
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    cult::dynamic_island::{DynamicIsland, IslandSize},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let ringing = Signal::new(false);
    Builder::new(move |_| {
        let island = if ringing.get() {
            DynamicIsland::new(
                "Call from Ada",
                IslandSize::Long,
                Text::new("Ada is calling"),
            )
        } else {
            DynamicIsland::new("Timer", IslandSize::Compact, Text::new("Timer 4:59"))
        };
        let toggle = ringing.clone();
        let button = Button::new("Change")
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                toggle.set(!toggle.get_untracked());
            });
        Column::new([Widget::from(island), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
    })
    .into()
}
```

## Examples

### Sizes

Between two of them it morphs.

```rust
use crate::ui::cult::dynamic_island::{DynamicIsland, IslandSize};
use incular::prelude::*;

pub fn sizes() -> Widget {
    let sizes = [
        ("Compact", IslandSize::Compact),
        ("Medium", IslandSize::Medium),
        ("Long", IslandSize::Long),
    ];
    Column::new(sizes.map(|(name, size)| DynamicIsland::new(name, size, Text::new(name))))
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
```

## ui/cult/dynamic_island.rs

```rust
//! A black pill that grows and shrinks around what it shows.

use super::super::theme::Theme;
use incular::{config::Clip, prelude::*, widgets::DefaultTextStyle};
use std::time::Duration;

/// How much room the island takes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum IslandSize {
    #[default]
    Compact,
    /// For a line of text.
    Medium,
    Long,
    Large,
    Tall,
}

impl IslandSize {
    /// Its width, height and radius.
    const fn shape(self) -> [f32; 3] {
        match self {
            Self::Compact => [150.0, 40.0, 20.0],
            Self::Medium => [235.0, 44.0, 22.0],
            Self::Long => [370.0, 84.0, 42.0],
            Self::Large => [370.0, 160.0, 42.0],
            Self::Tall => [370.0, 220.0, 42.0],
        }
    }
}

/// Build it with another size and content, and it moves there. Screen
/// readers are told about new content.
#[derive(Clone)]
pub struct DynamicIsland {
    label: String,
    size: IslandSize,
    content: Widget,
}

impl DynamicIsland {
    /// `label` names what is shown. Text in `content` is white by default.
    #[must_use]
    pub fn new(label: impl Into<String>, size: IslandSize, content: impl Into<Widget>) -> Self {
        Self {
            label: label.into(),
            size,
            content: content.into(),
        }
    }
}

impl From<DynamicIsland> for Widget {
    fn from(value: DynamicIsland) -> Self {
        const MOVE: Duration = Duration::from_millis(350);
        let [width, height, radius] = value.size.shape();
        // A key per label, so that new content fades in.
        let content = KeyedSubtree::new(
            ValueKey::new(value.label.clone()),
            Center::new(DefaultTextStyle::new(
                Theme::label(Color::WHITE),
                value.content,
            )),
        );
        let island = AnimatedContainer::new(MOVE)
            .width(width)
            .height(height)
            .padding(EdgeInsets::symmetric(16.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(Color::BLACK)
                    .border(Border::new(1.0, Color::rgba(255, 255, 255, 38)))
                    .border_radius(BorderRadius::circular(radius)),
            )
            .clip_behavior(Clip::AntiAlias)
            .child(AnimatedSwitcher::new(MOVE, Some(content.into())));
        Semantics::new(island)
            .role(SemanticRole::Status)
            .label(value.label)
            .live_region(true)
            .container(true)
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
