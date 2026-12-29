# Duration picker

Hours, minutes and seconds, each changed with the arrow keys or digits.

```sh
cargo incular add smoothui/duration_picker
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::smoothui::duration_picker::DurationPicker;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    DurationPicker::new("Timer", Signal::new(Duration::from_mins(25))).into()
}
```

## ui/smoothui/duration_picker.rs

```rust
//! Hours, minutes and seconds, each changed with the arrow keys or digits.

use super::super::{pressable::Pressable, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// The units, their seconds and the most of each.
const UNITS: [(&str, u64, u64); 3] = [("hours", 3600, 99), ("minutes", 60, 59), ("seconds", 1, 59)];

/// The length of time is a signal you own; parts of a second are dropped.
#[derive(Clone)]
pub struct DurationPicker {
    label: String,
    value: Signal<Duration>,
    longest: Duration,
    on_change: Option<Rc<dyn Fn(Duration)>>,
}

impl DurationPicker {
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<Duration>) -> Self {
        Self {
            label: label.into(),
            value,
            longest: Duration::from_secs(359_999),
            on_change: None,
        }
    }

    /// At most, and at first, 99:59:59.
    #[must_use]
    pub fn longest(mut self, longest: Duration) -> Self {
        self.longest = longest.min(Duration::from_secs(359_999));
        self
    }

    /// Called with the new length after the user changes it.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(Duration) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn set(&self, seconds: u64) {
        let value = Duration::from_secs(seconds).min(self.longest);
        if self.value.get_untracked() != value {
            self.value.set(value);
            if let Some(on_change) = &self.on_change {
                on_change(value);
            }
        }
    }

    /// Adds one of a unit, or takes one away, across the units: one second
    /// after 0:59 is 1:00.
    fn step(&self, unit: usize, up: bool) {
        let seconds = self.value.get_untracked().as_secs();
        let step = UNITS[unit].1;
        self.set(if up {
            seconds + step
        } else {
            seconds.saturating_sub(step)
        });
    }

    fn write(&self, unit: usize, count: u64) {
        let seconds = self.value.get_untracked().as_secs();
        let (_, size, _) = UNITS[unit];
        self.set(seconds - part(seconds, unit) * size + count * size);
    }

    /// Returns whether it used the key.
    fn key(&self, unit: usize, nodes: &[FocusNode; 3], code: Code) -> bool {
        match code {
            Code::ArrowUp => self.step(unit, true),
            Code::ArrowDown => self.step(unit, false),
            Code::ArrowLeft | Code::ArrowRight => {
                let next = if code == Code::ArrowLeft {
                    unit.checked_sub(1)
                } else {
                    Some(unit + 1)
                };
                if let Some(node) = next.and_then(|next| nodes.get(next)) {
                    node.request_focus();
                }
            }
            Code::Backspace | Code::Delete => self.write(unit, 0),
            _ => {
                let Some(digit) = digit(code) else {
                    return false;
                };
                // Digits come in from the right, like on a microwave.
                let count = part(self.value.get_untracked().as_secs(), unit) % 10 * 10 + digit;
                let fits = count <= UNITS[unit].2;
                self.write(unit, if fits { count } else { digit });
            }
        }
        true
    }

    fn segment(&self, unit: usize, nodes: &[FocusNode; 3], seconds: u64) -> Widget {
        let count = part(seconds, unit);
        let (name, _, most) = UNITS[unit];
        let (keys, up, down, all) = (self.clone(), self.clone(), self.clone(), nodes.clone());
        Pressable::new(format!("{}, {name}", self.label), move |theme, state| {
            let fill = if state.focus_visible || state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            Container::new()
                .width(44.0)
                .height(36.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius - 2.0)),
                )
                .child(Text::new(format!("{count:02}")).style(digits(theme.foreground)))
                .into()
        })
        .focus_node(nodes[unit].clone())
        .on_key(move |event| keys.key(unit, &all, event.code))
        .semantics(move |semantics| {
            let (up, down) = (up.clone(), down.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(count.to_string())
                .numeric_range(0.0, whole(most))
                .numeric_value(whole(count))
                .numeric_step(1.0)
                .on_increase(move || up.step(unit, true))
                .on_decrease(move || down.step(unit, false))
        })
        .into()
    }

    fn build(&self, nodes: &[FocusNode; 3], theme: &Theme) -> Widget {
        let seconds = self.value.get().as_secs();
        let mut parts = Vec::new();
        for unit in 0..UNITS.len() {
            if unit > 0 {
                let colon = Text::new(":").style(digits(theme.muted_foreground));
                parts.push(ExcludeSemantics::new(colon).into());
            }
            parts.push(self.segment(unit, nodes, seconds));
        }
        let row = Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(2.0);
        // Hours come first in every language.
        let row = Directionality::new(TextDirection::Ltr, row);
        let framed = Container::new().padding(EdgeInsets::all(4.0)).decoration(
            BoxDecoration::new()
                .border(Border::new(1.0, theme.input))
                .border_radius(BorderRadius::circular(theme.radius + 2.0)),
        );
        Semantics::new(framed.child(row))
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// How many of a unit are in `seconds`, less those in larger units.
fn part(seconds: u64, unit: usize) -> u64 {
    let (_, size, most) = UNITS[unit];
    seconds / size % (most + 1)
}

/// A count of a unit, which is below 100.
fn whole(count: u64) -> f64 {
    f64::from(u8::try_from(count).unwrap_or(u8::MAX))
}

fn digits(color: Color) -> TextStyle {
    Theme::mono(Theme::label(color).font_size(18.0))
}

const fn digit(code: Code) -> Option<u64> {
    Some(match code {
        Code::Digit0 | Code::Numpad0 => 0,
        Code::Digit1 | Code::Numpad1 => 1,
        Code::Digit2 | Code::Numpad2 => 2,
        Code::Digit3 | Code::Numpad3 => 3,
        Code::Digit4 | Code::Numpad4 => 4,
        Code::Digit5 | Code::Numpad5 => 5,
        Code::Digit6 | Code::Numpad6 => 6,
        Code::Digit7 | Code::Numpad7 => 7,
        Code::Digit8 | Code::Numpad8 => 8,
        Code::Digit9 | Code::Numpad9 => 9,
        _ => return None,
    })
}

impl From<DurationPicker> for Widget {
    fn from(value: DurationPicker) -> Self {
        Self::with_mounted_value(
            || [(); 3].map(|()| FocusNode::new()),
            move |nodes, context| value.build(nodes, &Theme::of(context)),
        )
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
