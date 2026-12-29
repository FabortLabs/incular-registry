# Halo button

A button with a rim of light, which says that it is working.

```sh
cargo incular add cult/halo_button
```

- Works with incular 0.1.6
- Also adds: cult/halo, motion, pressable, spinner, theme

## Usage

```rust
use crate::ui::cult::halo_button::HaloButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    let working = Signal::new(false);
    let start = working.clone();
    HaloButton::new("Generate", working)
        .busy("Generating")
        .on_press(move || {
            start.set(true);
        })
        .into()
}

/// Working
pub fn working() -> Widget {
    HaloButton::new("Generate", Signal::new(true))
        .busy("Generating")
        .into()
}
```

## Examples

### Working

```rust
use crate::ui::cult::halo_button::HaloButton;
use incular::prelude::*;

pub fn working() -> Widget {
    HaloButton::new("Generate", Signal::new(true))
        .busy("Generating")
        .into()
}
```

## ui/cult/halo_button.rs

```rust
//! A button with a rim of light, which says that it is working.

use super::{
    super::{motion::Looping, pressable::Pressable, spinner::Spinner, theme::Theme},
    halo::Halo,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// While `working` is true it can not be pressed, and shows `busy` instead of
/// its label.
#[derive(Clone)]
pub struct HaloButton {
    label: String,
    busy: String,
    working: Signal<bool>,
    on_press: Rc<dyn Fn()>,
}

impl HaloButton {
    #[must_use]
    pub fn new(label: impl Into<String>, working: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            busy: "Working".into(),
            working,
            on_press: Rc::new(|| {}),
        }
    }

    /// What it says while it works.
    #[must_use]
    pub fn busy(mut self, busy: impl Into<String>) -> Self {
        self.busy = busy.into();
        self
    }

    #[must_use]
    pub fn on_press(mut self, on_press: impl Fn() + 'static) -> Self {
        self.on_press = Rc::new(on_press);
        self
    }

    fn build(&self) -> Widget {
        let working = self.working.get();
        let said = if working { &self.busy } else { &self.label };
        let (text, on_press) = (said.clone(), self.on_press.clone());
        let button = Pressable::new(said.clone(), move |theme, state| {
            let fill = if state.hovered {
                theme.muted
            } else {
                theme.background
            };
            let label = if working {
                let style = Theme::label(theme.muted_foreground);
                waving(&text, &style)
            } else {
                let style = Theme::label(theme.foreground);
                Text::new(text.clone()).style(style).into()
            };
            let mut content = vec![label];
            if working {
                content.push(Spinner::new("").size(14.0).into());
            }
            Container::new()
                .height(40.0)
                .padding(EdgeInsets::symmetric(18.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(20.0)),
                )
                .child(
                    Row::new(content)
                        .main_axis_size(MainAxisSize::Min)
                        .spacing(8.0),
                )
                .into()
        })
        .radius(20.0)
        .enabled(!working)
        .on_press(move || on_press());
        Halo::new(working, button).radius(20.0).into()
    }
}

/// The letters go light and dark one after the other.
fn waving(text: &str, style: &TextStyle) -> Widget {
    let (text, style): (Rc<[char]>, _) = (text.chars().collect(), style.clone());
    Looping::new(Duration::from_millis(1600), move |phase| {
        let letters = text.iter().zip(0_u8..).map(|(letter, place)| {
            let away = f32::from(place).mul_add(-0.06, phase).rem_euclid(1.0);
            let light = (away * std::f32::consts::TAU).cos().mul_add(0.3, 0.7);
            Opacity::new(light, Text::new(letter.to_string()).style(style.clone()))
        });
        Row::new(letters).main_axis_size(MainAxisSize::Min).into()
    })
    .into()
}

impl From<HaloButton> for Widget {
    fn from(value: HaloButton) -> Self {
        Builder::new(move |_| value.build()).into()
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
