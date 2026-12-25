# Pill

A rounded label that can carry a state, a change and a button.

```sh
cargo incular add kibo/pill
```

- Works with incular 0.1.6
- Also adds: icon, kibo/status, pressable, theme

## Usage

```rust
use crate::ui::kibo::pill::{Pill, PillTone};
use incular::prelude::*;

pub fn preview() -> Widget {
    Pill::new("Deployed").tone(PillTone::Success).into()
}
```

## Examples

### Tones

```rust
use crate::ui::kibo::pill::{Pill, PillTone};
use incular::prelude::*;

pub fn tones() -> Widget {
    Wrap::new([
        Pill::new("Failed").tone(PillTone::Error),
        Pill::new("Slow").tone(PillTone::Warning),
        Pill::new("Planned").tone(PillTone::Info),
    ])
    .spacing(8.0)
    .run_spacing(8.0)
    .into()
}
```

### Pulsing

For what is still going on.

```rust
use crate::ui::kibo::pill::{Pill, PillTone};
use incular::prelude::*;

pub fn pulsing() -> Widget {
    Pill::new("Building").pulsing(PillTone::Info).into()
}
```

### Change

```rust
use crate::ui::kibo::pill::Pill;
use incular::prelude::*;

pub fn delta() -> Widget {
    Row::new([
        Pill::new("Visitors").delta(12),
        Pill::new("Errors").delta(-8),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}
```

### Removable

```rust
use crate::ui::kibo::pill::Pill;
use incular::prelude::*;

pub fn removable() -> Widget {
    Pill::new("rust").on_remove(|| {}).into()
}
```

## ui/kibo/pill.rs

```rust
//! A rounded label that can carry a state, a change and a button.

use super::{
    super::{
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::{Theme, hex},
    },
    status::dot,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PillTone {
    Success,
    Error,
    Warning,
    Info,
}

impl PillTone {
    const fn color(self) -> Color {
        match self {
            Self::Success => hex(0x10_b9_81),
            Self::Error => hex(0xef_44_44),
            Self::Warning => hex(0xf5_9e_0b),
            Self::Info => hex(0x3b_82_f6),
        }
    }
}

#[derive(Clone)]
pub struct Pill {
    label: String,
    tone: Option<(PillTone, bool)>,
    delta: Option<i32>,
    on_remove: Option<Rc<dyn Fn()>>,
}

impl Pill {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            tone: None,
            delta: None,
            on_remove: None,
        }
    }

    /// A coloured dot in front. The label should say what it means.
    #[must_use]
    pub fn tone(mut self, tone: PillTone) -> Self {
        self.tone = Some((tone, false));
        self
    }

    /// A dot that pings, for something going on now.
    #[must_use]
    pub fn pulsing(mut self, tone: PillTone) -> Self {
        self.tone = Some((tone, true));
        self
    }

    /// A change in percent, with an arrow up or down.
    #[must_use]
    pub fn delta(mut self, percent: i32) -> Self {
        self.delta = Some(percent);
        self
    }

    /// Adds a button that removes the pill.
    #[must_use]
    pub fn on_remove(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_remove = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let text = |text: String| -> Widget {
            Text::new(text)
                .style(Theme::small(theme.secondary_foreground))
                .max_lines(Some(1))
                .into()
        };
        let mut children: Vec<Widget> = Vec::new();
        children.extend(self.tone.map(|(tone, pulse)| dot(tone.color(), pulse)));
        children.push(text(self.label.clone()));
        if let Some(delta) = self.delta {
            let arrow = match delta {
                1.. => "↑ ",
                0 => "",
                _ => "↓ ",
            };
            children.push(text(format!("{arrow}{}%", delta.unsigned_abs())));
        }
        if let Some(on_remove) = self.on_remove.clone() {
            let button = Pressable::new(format!("Remove {}", self.label), |theme, state| {
                let fill = if state.hovered {
                    theme.background
                } else {
                    Color::TRANSPARENT
                };
                Container::new()
                    .width(24.0)
                    .height(24.0)
                    .alignment(Alignment::CENTER)
                    .decoration(
                        BoxDecoration::new()
                            .color(fill)
                            .border_radius(BorderRadius::circular(12.0)),
                    )
                    .child(icon(Glyph::Close, 12.0, theme.secondary_foreground))
                    .into()
            })
            .radius(12.0)
            .on_press(move || on_remove());
            children.push(button.into());
        }
        let end = if self.on_remove.is_some() { 4.0 } else { 12.0 };
        Container::new()
            .height(32.0)
            .padding(EdgeInsets::only(12.0, 0.0, end, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.secondary)
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(
                Row::new(children)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(8.0),
            )
            .into()
    }
}

impl From<Pill> for Widget {
    fn from(value: Pill) -> Self {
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
