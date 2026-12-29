# Save status

A small pill that says whether the user's work is saved.

```sh
cargo incular add kokonutui/save_status
```

- Works with incular 0.1.6
- Also adds: button, marks, motion, spinner, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    countdown::pause, kokonutui::save_status::{SaveState, SaveStatus},
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let state = Signal::new(SaveState::Saved("just now".into()));
    Builder::new(move |_| {
        let status = SaveStatus::new(state.get());
        // Your app saves; here, a pause stands in for it.
        let wait = |next: SaveState, status| {
            let state = state.clone();
            pause(Duration::from_secs(1), status, move || {
                state.set(next.clone());
            })
        };
        let status = match state.get() {
            SaveState::Unsaved => wait(SaveState::Saving, status),
            SaveState::Saving => wait(SaveState::Saved("just now".into()), status),
            _ => status.into(),
        };
        let edited = state.clone();
        let edit = Button::new("Edit")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || {
                edited.set(SaveState::Unsaved);
            });
        Row::new([status, edit.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}
```

## Examples

### Unsaved

```rust
use crate::ui::kokonutui::save_status::{SaveState, SaveStatus};
use incular::prelude::*;

pub fn unsaved() -> Widget {
    SaveStatus::new(SaveState::Unsaved).into()
}
```

### Saving

```rust
use crate::ui::kokonutui::save_status::{SaveState, SaveStatus};
use incular::prelude::*;

pub fn saving() -> Widget {
    SaveStatus::new(SaveState::Saving).into()
}
```

### Failed

With a way to try again.

```rust
use crate::ui::kokonutui::save_status::{SaveState, SaveStatus};
use incular::prelude::*;

pub fn failed() -> Widget {
    SaveStatus::new(SaveState::Failed).on_retry(|| {}).into()
}
```

## ui/kokonutui/save_status.rs

```rust
//! A small pill that says whether the user's work is saved.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    marks::{Mark, mark},
    motion::Looping,
    spinner::Spinner,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SaveState {
    /// There are changes that are not saved yet.
    Unsaved,
    Saving,
    /// With when, such as "just now".
    Saved(String),
    Failed,
}

/// Announced by assistive technology when it changes.
#[derive(Clone)]
pub struct SaveStatus {
    state: SaveState,
    on_retry: Option<Rc<dyn Fn()>>,
}

impl SaveStatus {
    #[must_use]
    pub fn new(state: SaveState) -> Self {
        Self {
            state,
            on_retry: None,
        }
    }

    /// Adds a button to a failure that tries again.
    #[must_use]
    pub fn on_retry(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_retry = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (text, color) = match &self.state {
            SaveState::Unsaved => ("Unsaved changes".into(), hex(0x00d9_7706)),
            SaveState::Saving => ("Saving…".into(), theme.muted_foreground),
            SaveState::Saved(when) if when.is_empty() => ("Saved".into(), hex(0x0016_a34a)),
            SaveState::Saved(when) => (format!("Saved {when}"), hex(0x0016_a34a)),
            SaveState::Failed => ("Could not save".into(), hex(0x00dc_2626)),
        };
        // Mixed with the text colour, it can be read on light and dark.
        let ink = mix(color, theme.foreground, 45);
        let glyph = match self.state {
            SaveState::Unsaved => dot(ink),
            SaveState::Saving => Spinner::new("Saving").size(14.0).color(ink).into(),
            SaveState::Saved(_) => mark(Mark::Done, 14.0, ink),
            SaveState::Failed => mark(Mark::Failed, 14.0, ink),
        };
        let said = Semantics::new(ExcludeSemantics::new(
            Row::new([
                glyph,
                Text::new(text.clone())
                    .style(Theme::small(ink).font_weight(FontWeight::MEDIUM))
                    .max_lines(Some(1))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0),
        ))
        .role(SemanticRole::Status)
        .label(text)
        .live_region(true);
        let pill = Container::new()
            .height(32.0)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.background, color, 12))
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(Center::new(said).width_factor(1.0));
        let mut parts: Vec<Widget> =
            vec![AnimatedSize::new(Duration::from_millis(200), pill).into()];
        if let (SaveState::Failed, Some(on_retry)) = (&self.state, self.on_retry.clone()) {
            let retry = Button::new("Try again")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_press(move || on_retry());
            parts.push(retry.into());
        }
        Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0)
            .into()
    }
}

/// A dot that breathes.
fn dot(color: Color) -> Widget {
    Looping::new(Duration::from_secs(2), move |phase| {
        let bright = (phase - 0.5).abs().mul_add(1.2, 0.4);
        let dot = Container::new().width(8.0).height(8.0).decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(4.0)),
        );
        Opacity::new(bright, dot).into()
    })
    .into()
}

impl From<SaveStatus> for Widget {
    fn from(value: SaveStatus) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
