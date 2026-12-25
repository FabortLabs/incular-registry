# Ripple button

A button with a wave that spreads from where it is pressed.

```sh
cargo incular add magicui/ripple_button
```

- Works with incular 0.1.6
- Also adds: drawing, letters, pressable, theme

## Usage

```rust
use crate::ui::magicui::ripple_button::RippleButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    RippleButton::new("Press me").on_press(|| {}).into()
}
```

## Examples

### Colour

```rust
use crate::ui::{magicui::ripple_button::RippleButton, theme::hex};
use incular::prelude::*;

pub fn color() -> Widget {
    RippleButton::new("Press me")
        .color(hex(0x25_63_eb))
        .on_press(|| {})
        .into()
}
```

### Disabled

```rust
use crate::ui::magicui::ripple_button::RippleButton;
use incular::prelude::*;

pub fn disabled() -> Widget {
    RippleButton::new("Do not press").enabled(false).into()
}
```

## ui/magicui/ripple_button.rs

```rust
//! A button with a wave that spreads from where it is pressed.

use super::super::{
    drawing::{fade, filling},
    letters::run,
    pressable::{Interaction, Pressable},
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, Listener, ValueKey},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct RippleButton {
    label: String,
    enabled: bool,
    color: Option<Color>,
    duration: Duration,
    on_press: Option<Rc<dyn Fn()>>,
}

impl RippleButton {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            color: None,
            duration: Duration::from_millis(600),
            on_press: None,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The colour of the wave. The default is that of the label.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How long the wave takes to fade.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    fn face(&self, theme: &Theme, state: Interaction, wave: Option<(u32, Offset)>) -> Widget {
        let shade = if state.hovered { 6 } else { 0 };
        let radius = BorderRadius::circular(theme.radius);
        let label = Container::new()
            .height(40.0)
            .padding(EdgeInsets::symmetric(20.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.background, theme.foreground, shade))
                    .border(Border::new(1.0, theme.border))
                    .border_radius(radius),
            )
            .child(
                Row::new([Text::new(self.label.clone())
                    .style(Theme::label(theme.foreground))
                    .max_lines(Some(1))])
                .main_axis_size(MainAxisSize::Min),
            );
        let color = self.color.unwrap_or(theme.foreground);
        let wave: Option<Widget> = wave.map(|(count, at)| {
            let spreading = run(1.0, self.duration, move |phase| {
                filling(Wave { phase, at, color }, draw)
            });
            let spreading = KeyedSubtree::new(ValueKey::new(count), spreading);
            Positioned::fill(IgnorePointer::new(ClipRRect::new(radius, spreading))).into()
        });
        let face = Stack::new(std::iter::once(label.into()).chain(wave));
        Opacity::new(if state.enabled { 1.0 } else { 0.5 }, face).into()
    }
}

#[derive(PartialEq)]
struct Wave {
    phase: f32,
    at: Offset,
    color: Color,
}

fn draw(wave: &Wave, canvas: &mut Canvas, size: Size) {
    let far = size.width.hypot(size.height);
    let spread = Curve::EaseOut.transform(wave.phase);
    let paint = Paint::new().color(fade(wave.color, (1.0 - wave.phase) * 0.25));
    canvas.draw_circle(wave.at, spread * far, &paint);
}

impl From<RippleButton> for Widget {
    fn from(value: RippleButton) -> Self {
        Self::with_mounted_value(
            || Signal::new(None::<(u32, Offset)>),
            move |wave, _| {
                let (drawn, shown) = (value.clone(), wave.get());
                let mut button = Pressable::new(value.label.clone(), move |theme, state| {
                    drawn.face(theme, state, shown)
                })
                .enabled(value.enabled);
                if let Some(on_press) = value.on_press.clone() {
                    button = button.on_press(move || on_press());
                }
                let (start, enabled) = (wave.clone(), value.enabled);
                Listener::new(button)
                    .on_pointer_down(move |event| {
                        if enabled {
                            let count = start.get_untracked().map_or(0, |(count, _)| count + 1);
                            start.set(Some((count, event.local_position)));
                        }
                    })
                    .into()
            },
        )
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
