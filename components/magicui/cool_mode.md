# Cool mode

Things that fly out from under the pointer when it presses.

```sh
cargo incular add magicui/cool_mode
```

- Works with incular 0.1.6
- Also adds: drawing, letters

## Usage

```rust
use crate::ui::{
    button::Button, icons::lucide, magicui::cool_mode::CoolMode, theme::hex,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let colors = [hex(0xef_44_44), hex(0xf5_9e_0b), hex(0x3b_82_f6)];
    let button = Button::new("Press me").on_press(|| {});
    CoolMode::new(button, move |index| {
        let color = colors[usize::from(index % 3)];
        vector(lucide::ROCKET, 24.0, color)
    })
    .into()
}
```

Its icons: `cargo incular add icons/lucide/rocket`

## ui/magicui/cool_mode.rs

```rust
//! Things that fly out from under the pointer when it presses.

use super::super::{drawing::scatter, letters::run};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree, Listener, ValueKey},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct CoolMode {
    child: Widget,
    thing: Rc<dyn Fn(u16) -> Widget>,
    count: u16,
    power: f32,
}

impl CoolMode {
    /// `thing` builds what flies, given its number: an icon, a picture or an
    /// emoji.
    #[must_use]
    pub fn new(child: impl Into<Widget>, thing: impl Fn(u16) -> Widget + 'static) -> Self {
        Self {
            child: child.into(),
            thing: Rc::new(thing),
            count: 14,
            power: 320.0,
        }
    }

    /// How many things fly out at each press.
    #[must_use]
    pub fn count(mut self, count: u16) -> Self {
        self.count = count;
        self
    }

    /// How fast they start, in pixels a second.
    #[must_use]
    pub fn power(mut self, speed: f32) -> Self {
        self.power = speed;
        self
    }

    fn flying(&self, press: u32, at: Offset, phase: f32) -> Widget {
        const GRAVITY: f32 = 700.0;
        let time = phase * SECONDS;
        let turns = u16::try_from(press % 89).unwrap_or_default();
        let things = (0..self.count).filter(|_| phase < 1.0).map(|index| {
            let part = |seed: u16| scatter(index ^ seed ^ turns.wrapping_mul(577));
            let (sin, cos) = part(0x11).mul_add(2.2, -1.1).sin_cos();
            let speed = part(0x22).mul_add(0.7, 0.3) * self.power;
            let thing =
                Transform::rotation(part(0x33).mul_add(8.0, -4.0) * time, (self.thing)(index));
            let thing = Opacity::new(((1.0 - phase) * 3.0).min(1.0), thing);
            // Its middle is where it is.
            Positioned::new(FractionalTranslation::new(Offset::new(-0.5, -0.5), thing))
                .left((sin * speed).mul_add(time, at.x))
                .top((-cos * speed).mul_add(time, (GRAVITY / 2.0 * time).mul_add(time, at.y)))
        });
        Stack::new(things).clip_behavior(Clip::None).into()
    }
}

/// How long things fly.
const SECONDS: f32 = 1.6;

impl From<CoolMode> for Widget {
    fn from(value: CoolMode) -> Self {
        Self::with_mounted_value(
            || Signal::new(None::<(u32, Offset)>),
            move |pressed, context| {
                let shown = pressed.get().filter(|_| !context.disable_animations());
                let flying: Option<Self> = shown.map(|(press, at)| {
                    let value = value.clone();
                    let flying = run(1.0, Duration::from_secs_f32(SECONDS), move |phase| {
                        value.flying(press, at, phase)
                    });
                    let flying = KeyedSubtree::new(ValueKey::new(press), flying);
                    Positioned::fill(IgnorePointer::new(ExcludeSemantics::new(flying))).into()
                });
                let start = pressed.clone();
                let child = Listener::new(value.child.clone()).on_pointer_down(move |event| {
                    let press = start.get_untracked().map_or(0, |(press, _)| press + 1);
                    start.set(Some((press, event.local_position)));
                });
                Stack::new(std::iter::once(child.into()).chain(flying))
                    .clip_behavior(Clip::None)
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
