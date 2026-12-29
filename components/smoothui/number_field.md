# Number field

A field for a number, with buttons to count it up and down.

```sh
cargo incular add smoothui/number_field
```

- Works with incular 0.1.6
- Also adds: icon, input, pressable, slider

## Usage

```rust
use crate::ui::{slider::Scale, smoothui::number_field::NumberField};
use incular::prelude::*;

pub fn preview() -> Widget {
    let guests = NumberField::new("Guests", Signal::new(2.0)).scale(Scale::new(1.0, 12.0, 1.0));
    SizedBox::new().width(180.0).child(guests).into()
}
```

## Examples

### Decimals

It writes as many as its step has.

```rust
use crate::ui::{slider::Scale, smoothui::number_field::NumberField};
use incular::prelude::*;

pub fn decimals() -> Widget {
    let dose =
        NumberField::new("Dose in grams", Signal::new(7.5)).scale(Scale::new(0.0, 20.0, 0.25));
    SizedBox::new().width(180.0).child(dose).into()
}
```

### Disabled

```rust
use crate::ui::smoothui::number_field::NumberField;
use incular::prelude::*;

pub fn disabled() -> Widget {
    let seats = NumberField::new("Seats", Signal::new(4.0)).enabled(false);
    SizedBox::new().width(180.0).child(seats).into()
}
```

## ui/smoothui/number_field.rs

```rust
//! A field for a number, with buttons to count it up and down.

use super::super::{
    icon::{Glyph, icon},
    input::Input,
    pressable::Pressable,
    slider::Scale,
};
use incular::prelude::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// The arrow keys step the number too. The number is a signal you own.
#[derive(Clone)]
pub struct NumberField {
    label: String,
    value: Signal<f64>,
    scale: Scale,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(f64)>>,
}

/// The state one mounted field keeps between builds.
struct Local {
    text: RefCell<TextEditingController>,
    /// The number the text stands for.
    shown: Rc<Cell<Option<f64>>>,
    /// The number that wrong text was typed over.
    kept: Signal<Option<f64>>,
}

impl NumberField {
    /// Takes whole numbers from 0 to 100 at first. `label` is the accessible
    /// name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            scale: Scale::new(0.0, 100.0, 1.0),
            enabled: true,
            on_change: None,
        }
    }

    #[must_use]
    pub const fn scale(mut self, scale: Scale) -> Self {
        self.scale = scale;
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called with the new number after the user changes it.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(f64) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn set(&self, value: f64) {
        if self.value.get_untracked().to_bits() != value.to_bits() {
            self.value.set(value);
            if let Some(on_change) = &self.on_change {
                on_change(value);
            }
        }
    }

    /// Moves to a value of the scale and writes it out.
    fn go(&self, local: &Local, value: f64) {
        let value = self.scale.snap(value);
        local.write(&self.scale, value);
        local.kept.set(None);
        self.set(value);
    }

    fn button(&self, local: &Rc<Local>, up: bool) -> Widget {
        let value = self.value.get();
        let (name, glyph, step, end) = if up {
            ("Increase", Glyph::Plus, self.scale.step(), self.scale.max())
        } else {
            (
                "Decrease",
                Glyph::Minus,
                -self.scale.step(),
                self.scale.min(),
            )
        };
        let (field, local) = (self.clone(), local.clone());
        let more = if up { value < end } else { value > end };
        Pressable::new(format!("{name} {}", self.label), move |theme, state| {
            let mut face = Container::new()
                .width(28.0)
                .height(28.0)
                .alignment(Alignment::CENTER);
            if state.hovered && state.enabled {
                face = face.decoration(
                    BoxDecoration::new()
                        .color(theme.accent)
                        .border_radius(BorderRadius::circular(theme.radius - 2.0)),
                );
            }
            let opacity = if state.enabled { 1.0 } else { 0.4 };
            Opacity::new(opacity, face.child(icon(glyph, 14.0, theme.foreground))).into()
        })
        // The arrow keys in the field do the same.
        .skip_traversal(true)
        .enabled(self.enabled && more)
        .on_press(move || field.go(&local, field.value.get_untracked() + step))
        .into()
    }

    fn build(&self, local: &Rc<Local>) -> Widget {
        let value = self.value.get();
        let is_value = |number: Option<f64>| number.map(f64::to_bits) == Some(value.to_bits());
        if !is_value(local.shown.get()) {
            // The app changed it. Text cannot change during a build, so the
            // field gets a new controller.
            local.shown.set(Some(value));
            let text = TextEditingController::with_text(self.scale.text(value));
            local.text.replace(text);
        }
        let (typing, typed) = (self.clone(), local.clone());
        let (submitting, submitted) = (self.clone(), local.clone());
        let (keys, keyed) = (self.clone(), local.clone());
        let range = format!(
            "From {} to {}",
            self.scale.text(self.scale.min()),
            self.scale.text(self.scale.max())
        );
        Input::new(self.label.clone(), local.text.borrow().clone())
            .description(range)
            .enabled(self.enabled)
            .invalid(is_value(local.kept.get()))
            .leading(self.button(local, false))
            .trailing(self.button(local, true))
            .on_change(move |text| typing.read(&typed, &text))
            .on_submit(move |_| submitting.go(&submitted, submitting.value.get_untracked()))
            .on_key(move |event| {
                let step = match event.code {
                    Code::ArrowUp => keys.scale.step(),
                    Code::ArrowDown => -keys.scale.step(),
                    _ => return false,
                };
                keys.go(&keyed, keys.value.get_untracked() + step);
                true
            })
            .into()
    }

    /// Takes typed text when it is a number of the scale. Enter brings the
    /// last such number back.
    fn read(&self, local: &Local, text: &str) {
        // Some keyboards write a comma for the decimal point.
        let number = text.trim().replace(',', ".").parse::<f64>().ok();
        let valid = number.filter(|number| (self.scale.min()..=self.scale.max()).contains(number));
        let kept = valid.is_none().then(|| self.value.get_untracked());
        local.kept.set(kept);
        if let Some(number) = valid {
            let number = self.scale.snap(number);
            local.shown.set(Some(number));
            self.set(number);
        }
    }
}

impl Local {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            text: RefCell::default(),
            shown: Rc::default(),
            kept: Signal::new(None),
        })
    }

    fn write(&self, scale: &Scale, value: f64) {
        self.shown.set(Some(value));
        self.text.borrow().set_text(scale.text(value));
    }
}

impl From<NumberField> for Widget {
    fn from(value: NumberField) -> Self {
        Self::with_mounted_value(Local::new, move |local, _| value.build(local))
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
