# Shortcut recorder

A field that takes the shortcut you press.

```sh
cargo incular add diceui/shortcut_recorder
```

- Works with incular 0.1.6
- Also adds: button, icon, kbd, pressable, theme

## Usage

```rust
use crate::ui::diceui::shortcut_recorder::ShortcutRecorder;
use incular::prelude::*;

pub fn preview() -> Widget {
    let recorder = ShortcutRecorder::new("Open the search", Signal::new(None));
    SizedBox::new().width(260.0).child(recorder).into()
}
```

## Examples

### Any key

It takes a key alone too, as games do.

```rust
use crate::ui::diceui::shortcut_recorder::ShortcutRecorder;
use incular::prelude::*;

pub fn any_key() -> Widget {
    let recorder = ShortcutRecorder::new("Jump", Signal::new(None)).accept(|_| true);
    SizedBox::new().width(260.0).child(recorder).into()
}
```

## ui/diceui/shortcut_recorder.rs

```rust
//! A field that takes the shortcut you press.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    kbd::Kbd,
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Keys held down and the one pressed with them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Shortcut {
    held: Vec<&'static str>,
    key: String,
}

impl Shortcut {
    /// What `event` presses, unless it is only a key to hold.
    #[must_use]
    pub fn from_event(event: &KeyboardEvent) -> Option<Self> {
        let held = [
            (Modifiers::CONTROL, "Ctrl"),
            (Modifiers::ALT, "Alt"),
            (Modifiers::SHIFT, "Shift"),
            (Modifiers::META, "Meta"),
        ];
        let held = held
            .into_iter()
            .filter(|(modifier, _)| event.modifiers.contains(*modifier))
            .map(|(_, name)| name)
            .collect();
        Some(Self {
            held,
            key: name(event.code)?,
        })
    }

    /// The names of the keys, in the order in which they are written.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        let key = std::iter::once(self.key.as_str());
        self.held.iter().copied().chain(key)
    }

    #[must_use]
    pub fn is_only_a_key(&self) -> bool {
        self.held.is_empty()
    }
}

impl std::fmt::Display for Shortcut {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let keys: Vec<&str> = self.keys().collect();
        formatter.write_str(&keys.join("+"))
    }
}

/// What is on the key, or `None` for keys that are held.
fn name(code: Code) -> Option<String> {
    let name = code.to_string();
    let held = ["Control", "Alt", "Shift", "Meta", "Super", "CapsLock", "Fn"];
    if held.iter().any(|held| name.starts_with(held)) || name == "Unidentified" {
        return None;
    }
    let short = name
        .strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
        .or_else(|| name.strip_prefix("Arrow"));
    Some(short.map_or_else(|| name.clone(), str::to_owned))
}

/// Press it, and then the keys. Escape stops it.
#[derive(Clone)]
pub struct ShortcutRecorder {
    label: String,
    shortcut: Signal<Option<Shortcut>>,
    accept: Rc<dyn Fn(&Shortcut) -> bool>,
}

impl ShortcutRecorder {
    /// It takes shortcuts that hold a key, and none that are a key alone.
    #[must_use]
    pub fn new(label: impl Into<String>, shortcut: Signal<Option<Shortcut>>) -> Self {
        Self {
            label: label.into(),
            shortcut,
            accept: Rc::new(|shortcut| !shortcut.is_only_a_key()),
        }
    }

    /// Which shortcuts it takes: not those that something else has, say.
    #[must_use]
    pub fn accept(mut self, accept: impl Fn(&Shortcut) -> bool + 'static) -> Self {
        self.accept = Rc::new(accept);
        self
    }

    fn field(&self, recording: &Signal<bool>) -> Widget {
        let (shortcut, waits) = (self.shortcut.get(), recording.get());
        let spoken = match &shortcut {
            _ if waits => "Press the keys".to_owned(),
            Some(shortcut) => shortcut.to_string(),
            None => "None".to_owned(),
        };
        let words = spoken.clone();
        let (own, listening, start) = (self.clone(), recording.clone(), recording.clone());
        Pressable::new(self.label.clone(), move |theme, _| {
            let shown: Widget = match &shortcut {
                Some(shortcut) if !waits => Kbd::new(shortcut.keys()).into(),
                _ => Text::new(words.clone())
                    .style(Theme::text(theme.muted_foreground))
                    .into(),
            };
            let line = if waits { theme.ring } else { theme.input };
            Container::new()
                .height(36.0)
                .padding(EdgeInsets::symmetric(12.0, 0.0))
                .alignment(Alignment::CENTER_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border(Border::new(1.0, line))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(shown)
                .into()
        })
        .on_key(move |event| {
            if !listening.get_untracked() {
                return false;
            }
            if event.code == Code::Tab && event.modifiers.is_empty() {
                listening.set(false);
                return false;
            }
            if event.code == Code::Escape {
                listening.set(false);
            } else if let Some(pressed) = Shortcut::from_event(event)
                && (own.accept)(&pressed)
            {
                own.shortcut.set(Some(pressed));
                listening.set(false);
            }
            true
        })
        .semantics(move |semantics| semantics.value(spoken.clone()).live_region(true))
        .on_press(move || {
            start.set(true);
        })
        .into()
    }
}

impl From<ShortcutRecorder> for Widget {
    fn from(value: ShortcutRecorder) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |recording, _| {
                let clear = value.shortcut.clone();
                let clear: Option<Self> = value.shortcut.get().is_some().then(|| {
                    Button::icon("Clear", |color| icon(Glyph::Close, 14.0, color))
                        .variant(ButtonVariant::Ghost)
                        .on_press(move || {
                            clear.set(None);
                        })
                        .into()
                });
                let field = Expanded::new(value.field(recording)).into();
                Row::new(std::iter::once(field).chain(clear))
                    .spacing(4.0)
                    .into()
            },
        )
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
