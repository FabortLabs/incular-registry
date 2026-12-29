# Relay code

An invite code that can be copied, or changed for a new one.

```sh
cargo incular add smoothui/relay_code
```

- Works with incular 0.1.6
- Also adds: clipboard, countdown, icon, letters, marks, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::relay_code::RelayCode;
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your server makes the codes; here, there are only four.
    let codes = ["PIER-7Q2M", "TIDE-4X9K", "MOOR-8R3T", "KEEL-5W6H"];
    let code = Signal::new(codes[0].to_string());
    let own = code.clone();
    let renew = move || {
        let now = own.get_untracked();
        let place = codes.iter().position(|code| *code == now);
        let next = place.map_or(0, |place| (place + 1) % codes.len());
        own.set(codes[next].to_string());
    };
    RelayCode::new(code, renew).into()
}
```

## ui/smoothui/relay_code.rs

```rust
//! An invite code that can be copied, or changed for a new one.

use super::super::{
    clipboard::Clipboard,
    countdown::pause,
    icon::{Glyph, icon},
    letters::{run, scrambled},
    marks::{Mark, mark},
    motion::{glide, step},
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{rc::Rc, time::Duration};

/// The code is a signal you own.
#[derive(Clone)]
pub struct RelayCode {
    code: Signal<String>,
    on_renew: Rc<dyn Fn()>,
}

struct Local {
    /// How often it was changed.
    turns: Signal<u16>,
    copied: Signal<bool>,
}

impl RelayCode {
    /// Set `code` in `on_renew`, or when your server has a new one.
    #[must_use]
    pub fn new(code: Signal<String>, on_renew: impl Fn() + 'static) -> Self {
        Self {
            code,
            on_renew: Rc::new(on_renew),
        }
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let (code, turns) = (self.code.get(), local.turns.get());
        let copied = local.copied.get();
        let style = Theme::mono(Theme::text(theme.primary_foreground))
            .font_size(18.0)
            .line_height(Some(1.2));
        let shown = code.clone();
        // The letters settle one after the other each time it changes.
        let letters = run(f32::from(turns), Duration::from_millis(700), move |phase| {
            let settled = if phase >= f32::from(turns) {
                1.0
            } else {
                phase.fract()
            };
            let (turn, _) = step(settled, 14);
            let jumble = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
            let text = if settled < 1.0 {
                scrambled(&shown, jumble, settled, turn + 1)
            } else {
                shown.clone()
            };
            Text::new(text)
                .style(style.clone())
                .max_lines(Some(1))
                .into()
        });
        let letters = Semantics::new(letters)
            .role(SemanticRole::Text)
            .label(format!("Code {code}"))
            .live_region(true)
            .exclude_semantics(true)
            .container(true);
        let (renew, count) = (self.on_renew.clone(), local.turns.clone());
        let renew = button("New code", move |color| {
            let turn = f32::from(turns) * std::f32::consts::TAU;
            glide(turn, turn, Duration::from_millis(400), move |turn: f32| {
                Transform::rotation(turn, mark(Mark::Retry, 16.0, color)).into()
            })
        })
        .on_press(move || {
            renew();
            count.update(|count| *count = count.wrapping_add(1));
        });
        let (clipboard, done) = (Clipboard::of(context), local.copied.clone());
        let label = if copied { "Copied" } else { "Copy code" };
        let copy = button(label, move |color| {
            if copied {
                return icon(Glyph::Check, 16.0, color);
            }
            Text::new("Copy").style(Theme::label(color)).into()
        })
        .on_press(move || {
            if clipboard.write(&code) {
                done.set(true);
            }
        });
        let copy: Widget = if copied {
            let done = local.copied.clone();
            pause(Duration::from_millis(1_800), copy, move || {
                done.set(false);
            })
        } else {
            copy.into()
        };
        let row = Row::new([letters.into(), renew.into(), copy])
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        Container::new()
            .padding(EdgeInsets::only(16.0, 6.0, 6.0, 6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.primary)
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(row)
            .into()
    }
}

fn button(label: &str, draw: impl Fn(Color) -> Widget + 'static) -> Pressable {
    Pressable::new(label, move |theme, state| {
        let strength = if state.hovered { 1.0 } else { 0.7 };
        let inside = Opacity::new(strength, draw(theme.primary_foreground));
        Container::new()
            .height(36.0)
            .padding(EdgeInsets::symmetric(10.0, 0.0))
            .child(Center::new(inside).width_factor(1.0))
            .into()
    })
    .radius(10.0)
}

impl From<RelayCode> for Widget {
    fn from(value: RelayCode) -> Self {
        Self::with_mounted_value(
            || Local {
                turns: Signal::new(0),
                copied: Signal::new(false),
            },
            move |local, context| value.build(local, context),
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
