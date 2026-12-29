# Command button

A button with its shortcut on it, drawn as keys that go down when they are pressed.

```sh
cargo incular add kokonutui/command_button
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::{
    kokonutui::command_button::{CommandButton, CommandKey, CommandKeys},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (CommandKeys::new(), Signal::new("Nothing yet")),
        |(keys, last), context| {
            let button = |label: &str, key, says: &'static str| {
                let last = last.clone();
                CommandButton::new(label, key, keys, move || {
                    last.set(says);
                })
            };
            let buttons = Wrap::new([
                button("Search", CommandKey::new(Code::KeyK, "K"), "Searching"),
                button(
                    "New window",
                    CommandKey::new(Code::KeyN, "N").shift(),
                    "A new window",
                ),
                button("Send", CommandKey::new(Code::Enter, "↵"), "Sent"),
            ])
            .spacing(8.0)
            .run_spacing(8.0);
            let color = Theme::of(context).muted_foreground;
            let last = Text::new(last.get()).style(Theme::text(color));
            let all = Column::new([Widget::from(buttons), last.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0);
            keys.listen(Padding::new(EdgeInsets::all(8.0), all))
        },
    )
}
```

## ui/kokonutui/command_button.rs

```rust
//! A button with its shortcut on it, drawn as keys that go down when they are
//! pressed.

use super::super::{
    drawing::fade,
    motion::glide,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    rc::Rc,
    time::Duration,
};

/// Control, or Command, and one more key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandKey {
    code: Code,
    name: String,
    shift: bool,
    alt: bool,
}

impl CommandKey {
    /// `name` is what is written on the key.
    #[must_use]
    pub fn new(code: Code, name: impl Into<String>) -> Self {
        Self {
            code,
            name: name.into(),
            shift: false,
            alt: false,
        }
    }

    #[must_use]
    pub const fn shift(mut self) -> Self {
        self.shift = true;
        self
    }

    #[must_use]
    pub const fn alt(mut self) -> Self {
        self.alt = true;
        self
    }

    fn is_pressed_by(&self, event: &KeyboardEvent) -> bool {
        let held = event.modifiers;
        event.code == self.code
            && held.intersects(COMMAND)
            && held.contains(Modifiers::SHIFT) == self.shift
            && held.contains(Modifiers::ALT) == self.alt
    }

    /// The names of the keys, and the codes of which one is enough.
    fn keys(&self) -> Vec<(&str, Vec<Code>)> {
        let command = if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        };
        let mut keys = vec![(command, CONTROLS.to_vec())];
        if self.alt {
            keys.push(("Alt", vec![Code::AltLeft, Code::AltRight]));
        }
        if self.shift {
            keys.push(("Shift", vec![Code::ShiftLeft, Code::ShiftRight]));
        }
        keys.push((&self.name, vec![self.code]));
        keys
    }
}

const COMMAND: Modifiers = Modifiers::CONTROL.union(Modifiers::META);
const CONTROLS: [Code; 4] = [
    Code::ControlLeft,
    Code::ControlRight,
    Code::MetaLeft,
    Code::MetaRight,
];

struct Listening {
    id: u64,
    key: CommandKey,
    on_press: Rc<dyn Fn()>,
}

/// Hears the shortcuts of the buttons that are given a clone of it.
#[derive(Clone)]
pub struct CommandKeys {
    down: Signal<BTreeSet<Code>>,
    buttons: Rc<RefCell<Vec<Listening>>>,
    next: Rc<Cell<u64>>,
}

impl Default for CommandKeys {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandKeys {
    #[must_use]
    pub fn new() -> Self {
        Self {
            down: Signal::new(BTreeSet::new()),
            buttons: Rc::default(),
            next: Rc::default(),
        }
    }

    /// The part of the app in which the shortcuts work, usually all of it.
    #[must_use]
    pub fn listen(&self, child: impl Into<Widget>) -> Widget {
        let (keys, down) = (self.clone(), self.down.clone());
        Focus::new(child)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |inside| {
                if !inside {
                    // Their coming up is not heard here any more.
                    down.set(BTreeSet::new());
                }
            })
            .on_key_event(move |_, event| {
                if keys.hear(&event) {
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            })
            .into()
    }

    /// Whether one of the buttons took it.
    fn hear(&self, event: &KeyboardEvent) -> bool {
        let is_down = event.state.is_down();
        self.down.update(|down| {
            if is_down {
                down.insert(event.code);
            } else {
                down.remove(&event.code);
            }
        });
        if !is_down {
            return false;
        }
        let buttons = self.buttons.borrow();
        let pressed = buttons.iter().find(|one| one.key.is_pressed_by(event));
        let pressed = pressed.map(|one| one.on_press.clone());
        // It may take the button away.
        drop(buttons);
        if let Some(press) = pressed.as_ref().filter(|_| !event.repeat) {
            press();
        }
        pressed.is_some()
    }

    fn add(&self, id: u64, key: &CommandKey, on_press: &Rc<dyn Fn()>) {
        self.remove(id);
        self.buttons.borrow_mut().push(Listening {
            id,
            key: key.clone(),
            on_press: on_press.clone(),
        });
    }

    fn remove(&self, id: u64) {
        self.buttons.borrow_mut().retain(|one| one.id != id);
    }
}

#[derive(Clone)]
pub struct CommandButton {
    label: String,
    key: CommandKey,
    keys: CommandKeys,
    on_press: Rc<dyn Fn()>,
}

impl CommandButton {
    /// `on_press` is called for the button and for the shortcut, wherever
    /// focus is in what `keys` listens to.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        key: CommandKey,
        keys: &CommandKeys,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            key,
            keys: keys.clone(),
            on_press: Rc::new(on_press),
        }
    }

    fn button(&self) -> Widget {
        const RADIUS: f32 = 12.0;
        let value = self.clone();
        let names: Vec<&str> = self.key.keys().into_iter().map(|key| key.0).collect();
        let hint = names.join("+");
        let on_press = self.on_press.clone();
        Pressable::new(self.label.clone(), move |theme, state| {
            let label = Text::new(value.label.clone()).style(Theme::label(theme.foreground));
            let down = value.keys.down.get();
            let caps = value.key.keys().into_iter().map(|(name, codes)| {
                let pressed = state.pressed || codes.iter().any(|code| down.contains(code));
                cap(name, pressed, theme)
            });
            let caps = Row::new(caps)
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0);
            let fill = if state.hovered {
                theme.accent
            } else {
                theme.card
            };
            Container::new()
                .height(40.0)
                .padding(EdgeInsets::only(14.0, 0.0, 8.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(RADIUS)),
                )
                .child(
                    Row::new([Widget::from(label), ExcludeSemantics::new(caps).into()])
                        .main_axis_size(MainAxisSize::Min)
                        .spacing(12.0),
                )
                .into()
        })
        .radius(RADIUS)
        .semantics(move |own| own.hint(hint.clone()))
        .on_press(move || on_press())
        .into()
    }
}

/// It stands above its base, and sinks onto it.
fn cap(name: &str, pressed: bool, theme: &Theme) -> Widget {
    const HEIGHT: f32 = 24.0;
    const DEPTH: f32 = 2.0;
    let place = if pressed { DEPTH } else { 0.0 };
    let (name, theme) = (name.to_owned(), *theme);
    glide(
        place,
        place,
        Duration::from_millis(90),
        move |place: f32| {
            let base = mix(theme.border, theme.foreground, 12);
            let face = |color: Color, line: Color| {
                BoxDecoration::new()
                    .color(color)
                    .border(Border::new(1.0, line))
                    .border_radius(BorderRadius::circular(6.0))
            };
            let style = Theme::small(theme.muted_foreground).font_weight(FontWeight::MEDIUM);
            let top = Container::new()
                .height(HEIGHT)
                .constraints(Constraints::new(HEIGHT, f32::INFINITY, HEIGHT, HEIGHT))
                .padding(EdgeInsets::symmetric(6.0, 0.0))
                .decoration(face(theme.background, theme.border))
                .child(Center::new(Text::new(name.clone()).style(style)).width_factor(1.0));
            let shade = Container::new().decoration(face(base, fade(base, 0.0)));
            Stack::new([
                Positioned::fill(shade).top(DEPTH).into(),
                Widget::from(Padding::new(
                    EdgeInsets::only(0.0, place, 0.0, DEPTH - place),
                    top,
                )),
            ])
            .into()
        },
    )
}

impl From<CommandButton> for Widget {
    fn from(value: CommandButton) -> Self {
        let keys = value.keys.clone();
        Self::with_mounted_value_and_deactivate(
            move || {
                let id = keys.next.get();
                keys.next.set(id + 1);
                (keys.clone(), id)
            },
            move |(_, id), _| {
                value.keys.add(*id, &value.key, &value.on_press);
                value.button()
            },
            |(keys, id)| keys.remove(*id),
        )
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
