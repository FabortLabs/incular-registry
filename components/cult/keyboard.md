# Keyboard

A keyboard whose keys go down with those that you press, or that can be pressed itself.

```sh
cargo incular add cult/keyboard
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::{cult::keyboard::Keyboard, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let last = Signal::new(String::new());
    let show = last.clone();
    let keyboard = Keyboard::new("Keyboard").on_key(move |code| {
        last.set(code.to_string());
    });
    let shown = Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        let last = show.get();
        let text = if last.is_empty() {
            "Press a key".into()
        } else {
            last
        };
        Text::new(text).style(style).into()
    });
    Column::new([Widget::from(keyboard), shown.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
```

## ui/cult/keyboard.rs

```rust
//! A keyboard whose keys go down with those that you press, or that can be
//! pressed itself.

use super::super::{
    pressable::focus_ring,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior, Listener},
};
use std::{collections::BTreeSet, rc::Rc};

/// A key: where it is, what is on it, and how wide it is.
type Key = (Code, &'static str, f32);

const ROWS: [&[Key]; 5] = [
    &[
        (Code::Backquote, "`", 1.0),
        (Code::Digit1, "1", 1.0),
        (Code::Digit2, "2", 1.0),
        (Code::Digit3, "3", 1.0),
        (Code::Digit4, "4", 1.0),
        (Code::Digit5, "5", 1.0),
        (Code::Digit6, "6", 1.0),
        (Code::Digit7, "7", 1.0),
        (Code::Digit8, "8", 1.0),
        (Code::Digit9, "9", 1.0),
        (Code::Digit0, "0", 1.0),
        (Code::Minus, "-", 1.0),
        (Code::Equal, "=", 1.0),
        (Code::Backspace, "delete", 1.5),
    ],
    &[
        (Code::Tab, "tab", 1.5),
        (Code::KeyQ, "Q", 1.0),
        (Code::KeyW, "W", 1.0),
        (Code::KeyE, "E", 1.0),
        (Code::KeyR, "R", 1.0),
        (Code::KeyT, "T", 1.0),
        (Code::KeyY, "Y", 1.0),
        (Code::KeyU, "U", 1.0),
        (Code::KeyI, "I", 1.0),
        (Code::KeyO, "O", 1.0),
        (Code::KeyP, "P", 1.0),
        (Code::BracketLeft, "[", 1.0),
        (Code::BracketRight, "]", 1.0),
        (Code::Backslash, "\\", 1.0),
    ],
    &[
        (Code::CapsLock, "caps", 1.75),
        (Code::KeyA, "A", 1.0),
        (Code::KeyS, "S", 1.0),
        (Code::KeyD, "D", 1.0),
        (Code::KeyF, "F", 1.0),
        (Code::KeyG, "G", 1.0),
        (Code::KeyH, "H", 1.0),
        (Code::KeyJ, "J", 1.0),
        (Code::KeyK, "K", 1.0),
        (Code::KeyL, "L", 1.0),
        (Code::Semicolon, ";", 1.0),
        (Code::Quote, "'", 1.0),
        (Code::Enter, "return", 1.75),
    ],
    &[
        (Code::ShiftLeft, "shift", 2.25),
        (Code::KeyZ, "Z", 1.0),
        (Code::KeyX, "X", 1.0),
        (Code::KeyC, "C", 1.0),
        (Code::KeyV, "V", 1.0),
        (Code::KeyB, "B", 1.0),
        (Code::KeyN, "N", 1.0),
        (Code::KeyM, "M", 1.0),
        (Code::Comma, ",", 1.0),
        (Code::Period, ".", 1.0),
        (Code::Slash, "/", 1.0),
        (Code::ShiftRight, "shift", 2.25),
    ],
    &[
        (Code::ControlLeft, "ctrl", 1.25),
        (Code::AltLeft, "alt", 1.25),
        (Code::MetaLeft, "meta", 1.25),
        (Code::Space, "", 6.25),
        (Code::MetaRight, "meta", 1.25),
        (Code::AltRight, "alt", 1.25),
        (Code::ArrowLeft, "‹", 1.0),
        (Code::ArrowRight, "›", 1.0),
    ],
];
/// How wide every row and the case around it are, in keys.
const WIDTH: f32 = 15.02;

/// Press it first: then it hears the keyboard. Tab goes on to what follows.
#[derive(Clone)]
pub struct Keyboard {
    label: String,
    width: f32,
    on_key: Option<Rc<dyn Fn(Code)>>,
}

#[derive(Clone)]
struct Local {
    node: FocusNode,
    focused: Signal<bool>,
    down: Signal<BTreeSet<Code>>,
}

impl Keyboard {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            width: 420.0,
            on_key: None,
        }
    }

    /// Defaults to 420.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Called for each key that goes down, here or on the real keyboard.
    #[must_use]
    pub fn on_key(mut self, callback: impl Fn(Code) + 'static) -> Self {
        self.on_key = Some(Rc::new(callback));
        self
    }

    fn press(&self, local: &Local, code: Code) {
        let is_down = local.down.get_untracked().contains(&code);
        if !is_down {
            local.down.update(|down| {
                down.insert(code);
            });
            if let Some(on_key) = &self.on_key {
                on_key(code);
            }
        }
    }

    fn key(&self, (code, name, wide): Key, unit: f32, local: &Local) -> Widget {
        let is_down = local.down.get().contains(&code);
        let (face, side) = if is_down {
            (hex(0x3f_3f_46), hex(0x18_18_1b))
        } else {
            (hex(0x27_27_2a), hex(0x09_09_0b))
        };
        let size = if name.chars().count() > 1 { 0.27 } else { 0.38 };
        let text = Text::new(name)
            .style(
                Theme::small(hex(0xe4_e4_e7))
                    .font_size(unit * size)
                    .line_height_absolute(unit * 0.6),
            )
            .max_lines(Some(1));
        let gap = unit * 0.08;
        let sunk = if is_down { 1.0 } else { 0.0 };
        let depth = unit.mul_add(0.06, -sunk).max(0.0);
        let edge = BoxShadow::new(side, Offset::new(0.0, depth), 0.0, 0.0);
        let key = Container::new()
            .width(unit.mul_add(wide, -gap))
            .height(unit - gap)
            .decoration(
                BoxDecoration::new()
                    .color(face)
                    .border_radius(BorderRadius::circular(unit * 0.16))
                    .box_shadow([edge]),
            )
            .child(Center::new(FittedBox::new(text).fit(BoxFit::ScaleDown)));
        let key = Transform::translation(Offset::new(0.0, sunk), key);
        let (own, press, node) = (self.clone(), local.clone(), local.node.clone());
        let (up, away) = (local.down.clone(), local.down.clone());
        let release = move |down: &Signal<BTreeSet<Code>>| {
            down.update(|down| {
                down.remove(&code);
            });
        };
        Listener::new(key)
            .behavior(HitTestBehavior::Opaque)
            .on_pointer_down(move |_| {
                node.request_focus();
                own.press(&press, code);
            })
            .on_pointer_up(move |_| release(&up))
            .on_pointer_cancel(move |_| release(&away))
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let unit = self.width / WIDTH;
        let rows = ROWS.map(|row| {
            let keys = row.iter().map(|key| self.key(*key, unit, local));
            Row::new(keys)
                .main_axis_size(MainAxisSize::Min)
                .spacing(unit * 0.08)
        });
        let keys = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(unit * 0.08);
        let case = Container::new()
            .padding(EdgeInsets::all(unit * 0.3))
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x52_52_5b))
                    .border_radius(BorderRadius::circular(unit * 0.4))
                    .box_shadow(Theme::elevation()),
            )
            .child(keys);
        let case = focus_ring(theme, unit * 0.4, local.focused.get(), case);
        let (own, state) = (self.clone(), local.clone());
        let (focused, down) = (local.focused.clone(), local.down.clone());
        let heard = Focus::new(ExcludeSemantics::new(case))
            .node(local.node.clone())
            .on_focus_change(move |inside| {
                focused.set(inside);
                if !inside {
                    // Their coming up is not heard here any more.
                    down.set(BTreeSet::new());
                }
            })
            .on_key_event(move |_, event| {
                let known = ROWS
                    .iter()
                    .any(|row| row.iter().any(|key| key.0 == event.code));
                if !known || event.code == Code::Tab {
                    return KeyEventResult::Ignored;
                }
                if event.state.is_down() {
                    own.press(&state, event.code);
                } else {
                    state.down.update(|down| {
                        down.remove(&event.code);
                    });
                }
                // Shortcuts still reach whoever they are for.
                if event
                    .modifiers
                    .intersects(Modifiers::CONTROL | Modifiers::META)
                {
                    KeyEventResult::Ignored
                } else {
                    KeyEventResult::Handled
                }
            });
        Semantics::new(heard)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .into()
    }
}

impl From<Keyboard> for Widget {
    fn from(value: Keyboard) -> Self {
        let local = || Local {
            node: FocusNode::new(),
            focused: Signal::new(false),
            down: Signal::new(BTreeSet::new()),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
