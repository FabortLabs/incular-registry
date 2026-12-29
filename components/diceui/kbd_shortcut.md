# Kbd shortcut

Shortcuts written as text, shown as the keys of the computer.

```sh
cargo incular add diceui/kbd_shortcut
```

- Works with incular 0.1.6
- Also adds: kbd, theme

## Usage

```rust
use crate::ui::{diceui::kbd_shortcut::KbdShortcut, theme::Theme};
use incular::prelude::*;

fn list(mac: bool) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let rows = [
            ("Redo", KbdShortcut::new("mod+shift+z mod+y")),
            ("Move the line up", KbdShortcut::new("alt+up")),
            ("Send", KbdShortcut::new("mod+enter")),
            ("Pick several", KbdShortcut::new("shift").then("click")),
        ];
        let rows = rows.map(|(name, keys)| {
            let name = Text::new(name).style(Theme::text(theme.foreground));
            Row::new([Widget::from(Expanded::new(name)), keys.mac(mac).into()])
        });
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        SizedBox::new().width(360.0).child(rows).into()
    })
    .into()
}

pub fn preview() -> Widget {
    list(false)
}

/// On a Mac
pub fn mac() -> Widget {
    list(true)
}
```

## Examples

### On a Mac

```rust
use crate::ui::{diceui::kbd_shortcut::KbdShortcut, theme::Theme};
use incular::prelude::*;

fn list(mac: bool) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let rows = [
            ("Redo", KbdShortcut::new("mod+shift+z mod+y")),
            ("Move the line up", KbdShortcut::new("alt+up")),
            ("Send", KbdShortcut::new("mod+enter")),
            ("Pick several", KbdShortcut::new("shift").then("click")),
        ];
        let rows = rows.map(|(name, keys)| {
            let name = Text::new(name).style(Theme::text(theme.foreground));
            Row::new([Widget::from(Expanded::new(name)), keys.mac(mac).into()])
        });
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        SizedBox::new().width(360.0).child(rows).into()
    })
    .into()
}

pub fn mac() -> Widget {
    list(true)
}
```

## ui/diceui/kbd_shortcut.rs

```rust
//! Shortcuts written as text, shown as the keys of the computer.

use super::super::{kbd::Kbd, theme::Theme};
use incular::prelude::*;

/// Shortcuts such as `mod+shift+z`, with a space between alternatives.
///
/// `mod` is Command on a Mac and Ctrl elsewhere.
#[derive(Clone, Debug)]
pub struct KbdShortcut {
    keys: String,
    mac: bool,
    then: Option<String>,
}

/// What is on the cap of a key.
fn cap(key: &str, mac: bool) -> String {
    let key = key.to_lowercase();
    let cap = match (key.as_str(), mac) {
        ("mod" | "meta" | "cmd" | "command", true) => "⌘",
        ("mod" | "ctrl" | "control", false) => "Ctrl",
        ("ctrl" | "control", true) => "⌃",
        ("meta" | "cmd" | "command", false) => "Win",
        ("alt" | "option", true) => "⌥",
        ("alt" | "option", false) => "Alt",
        ("shift", true) => "⇧",
        ("shift", false) => "Shift",
        ("enter" | "return", _) => "Enter",
        ("esc" | "escape", _) => "Esc",
        ("space", _) => "Space",
        ("tab", _) => "Tab",
        ("backspace", _) => "Backspace",
        ("delete" | "del", _) => "Del",
        ("up", _) => "↑",
        ("down", _) => "↓",
        ("left", _) => "←",
        ("right", _) => "→",
        ("plus", _) => "+",
        _ => return key.to_uppercase(),
    };
    cap.into()
}

/// The caps of each alternative in `keys`.
#[must_use]
pub fn caps(keys: &str, mac: bool) -> Vec<Vec<String>> {
    let caps = |keys: &str| {
        let keys = keys.split('+').filter(|key| !key.is_empty());
        keys.map(|key| cap(key, mac)).collect()
    };
    keys.split_whitespace().map(caps).collect()
}

impl KbdShortcut {
    #[must_use]
    pub fn new(keys: impl Into<String>) -> Self {
        Self {
            keys: keys.into(),
            mac: cfg!(target_os = "macos"),
            then: None,
        }
    }

    /// Shows the keys of a Mac, or of other computers. Defaults to the one
    /// that the app was built for.
    #[must_use]
    pub const fn mac(mut self, mac: bool) -> Self {
        self.mac = mac;
        self
    }

    /// What to do while the keys are held, such as "click".
    #[must_use]
    pub fn then(mut self, then: impl Into<String>) -> Self {
        self.then = Some(then.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let word = |word: &str| {
            let style = Theme::small(theme.muted_foreground);
            Widget::from(Text::new(word).style(style))
        };
        let mut parts = Vec::new();
        for keys in caps(&self.keys, self.mac) {
            if !parts.is_empty() {
                parts.push(word("or"));
            }
            parts.push(Kbd::new(keys).into());
        }
        parts.extend(self.then.as_deref().map(word));
        Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
    }
}

impl From<KbdShortcut> for Widget {
    fn from(value: KbdShortcut) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
